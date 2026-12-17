//! Transporte da API v1: XML em `data=` form-encoded, apiKey no path da URL.

use std::collections::HashSet;
use std::sync::Mutex;

use reqwest::Method;
use reqwest::header::CONTENT_TYPE;

use crate::error::{Api, ApiError};
use crate::http::{Http, HttpOptions};
use crate::util::encode::{encode_component, ensure_no_dot_segments};
use crate::{Error, Result};

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.umov.me/CenterWeb/api";

/// Tamanho de página das listagens. É **configuração do seu ambiente** uMov.me (25, 50 ou 100),
/// e `<size>` na resposta é o tamanho da página recebida, não o total de registros.
///
/// Sem isso o SDK detecta o fim automaticamente, ao custo de no máximo uma requisição extra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSize {
    P25,
    P50,
    P100,
}

impl PageSize {
    pub fn get(self) -> usize {
        match self {
            Self::P25 => 25,
            Self::P50 => 50,
            Self::P100 => 100,
        }
    }
}

/// Lista de pares `chave=valor` da query string (ordem preservada).
pub(crate) type Query = Vec<(String, String)>;

pub(crate) struct Transport {
    http: Http,
    base_url: String,
    /// `None` quando o cliente foi criado só com credenciais v2.
    api_key: Option<String>,
    pub page_size: Option<PageSize>,
    /// Chaves já avisadas, para não repetir o aviso de pré-encode a cada requisição.
    warned_pre_encoded: Mutex<HashSet<String>>,
}

// Debug manual: a apiKey nunca aparece em `{:?}`.
impl std::fmt::Debug for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transport")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key.as_ref().map(|_| "***"))
            .field("page_size", &self.page_size)
            .finish_non_exhaustive()
    }
}

impl Transport {
    pub fn new(
        api_key: Option<String>,
        base_url: Option<String>,
        page_size: Option<PageSize>,
        http: &HttpOptions,
    ) -> Self {
        let base_url = base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        Self {
            http: Http::new(http),
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key: api_key.filter(|k| !k.is_empty()),
            page_size,
            warned_pre_encoded: Mutex::new(HashSet::new()),
        }
    }

    /// O token nunca aparece em logs nem em erros.
    pub fn redact(&self, text: &str) -> String {
        match &self.api_key {
            Some(key) => text.replace(key.as_str(), "***"),
            None => text.to_owned(),
        }
    }

    pub async fn get(&self, path: &str, query: &Query) -> Result<String> {
        self.request(Method::GET, path, query, None).await
    }

    pub async fn post(&self, path: &str, xml: &str) -> Result<String> {
        self.request(Method::POST, path, &Vec::new(), Some(xml)).await
    }

    pub async fn delete(&self, path: &str) -> Result<String> {
        self.request(Method::DELETE, path, &Vec::new(), None).await
    }

    async fn request(&self, method: Method, path: &str, query: &Query, xml: Option<&str>) -> Result<String> {
        let api_key = self.api_key.as_deref().ok_or_else(|| {
            Error::Config(
                "apiKey (API v1) não configurada — passe `api_key` ao UmovClient para usar os recursos XML/v1".into(),
            )
        })?;
        ensure_no_dot_segments(path)?;

        // Query encodada à mão: espaço → %20 e ':' → %3A, como a doc exige.
        let mut url = format!("{}/{api_key}/{path}", self.base_url);
        if !query.is_empty() {
            let qs: Vec<String> =
                query.iter().map(|(k, v)| format!("{}={}", encode_component(k), encode_component(v))).collect();
            url.push('?');
            url.push_str(&qs.join("&"));
        }
        let redacted = self.redact(&url);
        self.warn_pre_encoded(&method, &redacted, query);

        let form = xml.map(|body| format!("data={}", encode_component(body)));
        let raw = self
            .http
            .execute(&method, &redacted, || {
                let req = self.http.client.request(method.clone(), &url);
                match &form {
                    Some(body) => req.header(CONTENT_TYPE, "application/x-www-form-urlencoded").body(body.clone()),
                    None => req,
                }
            })
            .await?;

        if raw.status.is_success() {
            Ok(raw.body)
        } else {
            Err(ApiError::new(raw.status.as_u16(), Api::V1, method.as_str(), redacted, self.redact(&raw.body), vec![])
                .into())
        }
    }

    /// Avisa (uma vez por chave) quando um valor de query chega já percent-encodado.
    ///
    /// Modo de falha silencioso: quem migra de código que montava a query à mão passa
    /// `2026-10-14%2000:00:00`. Como o SDK encoda, o `%` vira `%25` e a API responde
    /// **200 com lista vazia**, sem erro. Um `%` solto (`50% off`) não dispara o aviso.
    fn warn_pre_encoded(&self, method: &Method, url: &str, query: &Query) {
        let suspicious: Vec<&str> =
            query.iter().filter(|(_, v)| looks_pre_encoded(v)).map(|(k, _)| k.as_str()).collect();
        if suspicious.is_empty() {
            return;
        }
        let mut warned = self.warned_pre_encoded.lock().unwrap_or_else(|e| e.into_inner());
        let new_keys: Vec<&str> = suspicious.into_iter().filter(|k| warned.insert((*k).to_owned())).collect();
        if !new_keys.is_empty() {
            tracing::warn!(
                %method,
                url,
                keys = new_keys.join(", "),
                "uMov.me: valor de query já percent-encodado. Passe o valor cru — o SDK encoda. \
                 Use '2026-10-14 00:00:00', não '2026-10-14%2000:00:00'. Encodado duas vezes, \
                 a API responde 200 com lista vazia."
            );
        }
    }
}

/// `%` seguido de dois dígitos hexadecimais.
fn looks_pre_encoded(value: &str) -> bool {
    value.as_bytes().windows(3).any(|w| w[0] == b'%' && w[1].is_ascii_hexdigit() && w[2].is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_valor_pre_encodado() {
        assert!(looks_pre_encoded("2026-10-14%2000:00:00"));
        assert!(looks_pre_encoded("%3a"));
        assert!(!looks_pre_encoded("50% off"));
        assert!(!looks_pre_encoded("2026-10-14 00:00:00"));
    }

    #[test]
    fn redige_a_api_key() {
        let t = Transport::new(Some("SEGREDO".into()), None, None, &HttpOptions::default());
        assert_eq!(t.redact("https://x/SEGREDO/agent.xml"), "https://x/***/agent.xml");
    }
}
