//! Núcleo HTTP compartilhado pelas APIs v1 e v2: rate limit, timeout e retry com backoff.
//!
//! Política (validada contra a API real no SDK TS):
//! - 429 é sempre retentado — a requisição foi rejeitada antes de ser processada.
//! - 504 e falha de rede só em métodos **idempotentes**: um POST que falhou depois de enviado
//!   pode já ter criado o recurso, então nunca é repetido.
//! - `Retry-After` do servidor é respeitado, com teto em `max_retry_delay`.

use std::time::Duration;

use reqwest::{Method, RequestBuilder, StatusCode, header::RETRY_AFTER};
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep};

use crate::{Error, Result};

/// Opções de rede comuns às duas APIs.
#[derive(Debug, Clone)]
pub(crate) struct HttpOptions {
    pub requests_per_second: f64,
    pub max_retries: u32,
    pub timeout: Duration,
    pub retry_base: Duration,
    pub max_retry_delay: Duration,
    pub client: Option<reqwest::Client>,
}

impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            // A uMov.me limita em 4 req/s por token.
            requests_per_second: 4.0,
            max_retries: 3,
            timeout: Duration::from_secs(30),
            retry_base: Duration::from_millis(500),
            max_retry_delay: Duration::from_secs(60),
            client: None,
        }
    }
}

/// Resposta crua: status final (sucesso OU erro não-retentável) e corpo em texto.
pub(crate) struct RawResponse {
    pub status: StatusCode,
    pub body: String,
}

/// Espaça as chamadas em `1/rps` segundos. Compartilhado entre todas as tarefas que usam o
/// mesmo cliente — é isso que limita a concorrência real ao ritmo que a API aceita.
struct RateLimiter {
    interval: Duration,
    next_slot: Mutex<Option<Instant>>,
}

impl RateLimiter {
    fn new(requests_per_second: f64) -> Self {
        let rps = if requests_per_second > 0.0 { requests_per_second } else { 4.0 };
        Self { interval: Duration::from_secs_f64(1.0 / rps), next_slot: Mutex::new(None) }
    }

    async fn acquire(&self) {
        // O lock é solto ao fim deste bloco, ANTES de dormir: as outras tarefas reservam
        // os próximos slots enquanto esta espera o seu.
        let wait = {
            let mut next = self.next_slot.lock().await;
            let now = Instant::now();
            let slot = next.map_or(now, |n| n.max(now));
            *next = Some(slot + self.interval);
            slot - now
        };
        if !wait.is_zero() {
            sleep(wait).await;
        }
    }
}

pub(crate) struct Http {
    pub client: reqwest::Client,
    limiter: RateLimiter,
    max_retries: u32,
    timeout: Duration,
    retry_base: Duration,
    max_retry_delay: Duration,
}

/// O cliente HTTP padrão do SDK: **não segue redirecionamentos**.
///
/// A API da uMov.me não redireciona. Seguir um redirect para outro domínio reenviaria o header
/// `AppKey` da v2 (o reqwest só remove os headers padrão, como `Authorization`) e, em 307/308,
/// também o corpo, que pode ter dados ou a senha do login. Com a política `none`, um 3xx
/// chega como erro da API em vez de ser seguido.
///
/// Quem passa o próprio cliente em `http_client` fica com a política de redirect dele.
pub(crate) fn default_client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        // Mesma condição em que `reqwest::Client::new()` entra em pânico: o TLS não inicializou.
        .expect("falha ao inicializar o cliente HTTP (TLS)")
}

impl Http {
    pub fn new(opts: &HttpOptions) -> Self {
        Self {
            client: opts.client.clone().unwrap_or_else(default_client),
            limiter: RateLimiter::new(opts.requests_per_second),
            max_retries: opts.max_retries,
            timeout: opts.timeout,
            retry_base: opts.retry_base,
            max_retry_delay: opts.max_retry_delay,
        }
    }

    fn backoff(&self, attempt: u32) -> Duration {
        self.retry_base.saturating_mul(2u32.saturating_pow(attempt))
    }

    /// Executa a requisição com rate limit e retry.
    ///
    /// `build` monta a requisição do zero a cada tentativa (um corpo multipart, por exemplo,
    /// não pode ser reaproveitado). `log_url` já deve vir redigida.
    pub async fn execute(
        &self,
        method: &Method,
        log_url: &str,
        build: impl Fn() -> RequestBuilder,
    ) -> Result<RawResponse> {
        let idempotent = *method != Method::POST;
        let mut attempt = 0;
        loop {
            self.limiter.acquire().await;
            tracing::debug!(%method, url = log_url, attempt, "uMov.me: requisição");

            let outcome = async {
                let res = build().timeout(self.timeout).send().await?;
                let status = res.status();
                let retry_after = res
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<f64>().ok())
                    .filter(|secs| secs.is_finite() && *secs > 0.0);
                let body = res.text().await?;
                Ok::<_, reqwest::Error>((status, retry_after, body))
            }
            .await;

            match outcome {
                Err(err) => {
                    if idempotent && attempt < self.max_retries {
                        tracing::debug!(%method, url = log_url, attempt, error = %err.without_url_ref(), "uMov.me: retry após falha de rede");
                        sleep(self.backoff(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(Error::Network {
                        method: method.to_string(),
                        url: log_url.to_owned(),
                        // `without_url` tira a URL (que na v1 contém a apiKey) da mensagem.
                        source: err.without_url(),
                    });
                }
                Ok((status, retry_after, body)) => {
                    if status.is_success() {
                        return Ok(RawResponse { status, body });
                    }
                    let retryable = status == StatusCode::TOO_MANY_REQUESTS
                        || (status == StatusCode::GATEWAY_TIMEOUT && idempotent);
                    if retryable && attempt < self.max_retries {
                        let wait = retry_after
                            .map(|secs| Duration::from_secs_f64(secs).min(self.max_retry_delay))
                            .unwrap_or_else(|| self.backoff(attempt));
                        tracing::debug!(%method, url = log_url, attempt, status = status.as_u16(), "uMov.me: retry");
                        sleep(wait).await;
                        attempt += 1;
                        continue;
                    }
                    tracing::warn!(%method, url = log_url, attempt, status = status.as_u16(), "uMov.me: erro HTTP");
                    return Ok(RawResponse { status, body });
                }
            }
        }
    }
}

/// `reqwest::Error` só expõe `without_url(self)`, que consome o erro; para logar sem perder
/// o valor usamos a mensagem da fonte, que não contém a URL.
trait WithoutUrlRef {
    fn without_url_ref(&self) -> String;
}

impl WithoutUrlRef for reqwest::Error {
    fn without_url_ref(&self) -> String {
        use std::error::Error as _;
        self.source().map_or_else(|| "erro de rede".to_owned(), |s| s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn rate_limiter_espaca_as_chamadas() {
        let limiter = RateLimiter::new(4.0);
        let start = Instant::now();
        for _ in 0..5 {
            limiter.acquire().await;
        }
        // 5 chamadas a 4 req/s: a 1ª é imediata, as outras 4 esperam 250ms cada.
        assert_eq!(start.elapsed(), Duration::from_millis(1000));
    }
}
