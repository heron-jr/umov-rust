//! Erros do SDK.
//!
//! Em TypeScript o SDK usa uma hierarquia de classes (`UmovNotFoundError extends UmovApiError`).
//! Em Rust o idiomático é um `enum` com uma variante por origem do erro, e o "tipo" do erro HTTP
//! vira um campo consultável ([`ApiError::kind`]). Assim o `match` do compilador obriga a tratar
//! (ou ignorar explicitamente) cada caso.

use std::fmt;

use crate::v2::V2Message;

/// `Result` com o [`Error`] do SDK como erro padrão.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Todo erro que o SDK pode devolver.
///
/// # Erros comuns
///
/// Toda chamada à API pode falhar com:
///
/// - [`Error::Api`]: a uMov.me respondeu com erro (4xx/5xx; na API 2.0, também HTTP 200 com
///   `code >= 400` no envelope). Use [`Error::kind`] ou [`Error::is_not_found`] para decidir o que fazer.
/// - [`Error::Network`]: falha de conexão ou timeout, depois de esgotadas as retentativas.
/// - [`Error::UnexpectedResponse`]: a API respondeu 2xx, mas num formato que o SDK não reconhece.
/// - [`Error::Config`] (só API v1): o cliente foi criado sem `api_key`.
///
/// Erros específicos de cada função, como [`Error::InvalidInput`] para lotes grandes demais,
/// estão na seção `# Errors` dela.
///
/// ```no_run
/// # async fn exemplo(umov: umov::UmovClient) -> umov::Result<()> {
/// match umov.agents().get("TEC-042").await {
///     Ok(agente) => println!("{}", agente.name),
///     Err(e) if e.is_not_found() => println!("agente não existe"),
///     Err(e) => return Err(e),
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A API respondeu com status de erro (ou, na v2, com `code >= 400` no envelope).
    #[error(transparent)]
    Api(Box<ApiError>),

    /// Falha de rede ou timeout — a requisição pode nem ter chegado à API.
    /// A URL já vem redigida (sem a apiKey).
    #[error("uMov.me: falha de rede/timeout em {method} {url}: {source}")]
    Network {
        method: String,
        url: String,
        #[source]
        source: reqwest::Error,
    },

    /// Uso do SDK sem a credencial necessária (ex.: recurso v1 sem `api_key`).
    #[error("uMov.me: configuração inválida — {0}")]
    Config(String),

    /// Argumento rejeitado pelo SDK antes de chamar a API (lote grande demais, refs de tipos
    /// diferentes num vínculo v2, mensagem longa demais…).
    #[error("uMov.me: argumento inválido — {0}")]
    InvalidInput(String),

    /// A API respondeu 2xx, mas num formato que o SDK não reconhece.
    #[error("uMov.me: resposta inesperada — {0}")]
    UnexpectedResponse(String),
}

impl Error {
    /// O erro HTTP da API, se for um.
    pub fn as_api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(e) => Some(e),
            _ => None,
        }
    }

    /// A categoria do erro HTTP, se for um erro da API.
    pub fn kind(&self) -> Option<ApiErrorKind> {
        self.as_api().map(ApiError::kind)
    }

    /// Atalho para `kind() == Some(ApiErrorKind::NotFound)`.
    pub fn is_not_found(&self) -> bool {
        self.kind() == Some(ApiErrorKind::NotFound)
    }
}

impl From<ApiError> for Error {
    fn from(e: ApiError) -> Self {
        Error::Api(Box::new(e))
    }
}

/// Qual das duas APIs gerou o erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    /// CenterWeb (XML).
    V1,
    /// API 2.0 (JSON).
    V2,
}

/// Categoria de um erro HTTP — equivale às subclasses do SDK TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiErrorKind {
    /// 400 — requisição malformada / validação de negócio.
    Validation,
    /// 401 — apiKey (v1) ou AppId/AppKey (v2) inválidos.
    Auth,
    /// 404 — registro não encontrado.
    NotFound,
    /// 429 — rate limit excedido (já retentado pelo SDK).
    RateLimited,
    /// 501 — entidade não habilitada para API neste ambiente.
    NotEnabled,
    /// 504 — timeout no servidor.
    Timeout,
    /// Qualquer outro status.
    Other,
}

impl ApiErrorKind {
    fn from_status(status: u16) -> Self {
        match status {
            400 => Self::Validation,
            401 => Self::Auth,
            404 => Self::NotFound,
            429 => Self::RateLimited,
            501 => Self::NotEnabled,
            504 => Self::Timeout,
            _ => Self::Other,
        }
    }
}

/// Erro HTTP devolvido pela API.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ApiError {
    /// Status HTTP (ou o `code` do envelope v2 quando a API responde 200 com erro dentro).
    pub status: u16,
    pub api: Api,
    pub method: String,
    /// URL já redigida: a apiKey vira `***`.
    pub url: String,
    /// Corpo da resposta, também redigido.
    pub response_body: String,
    /// Mensagem de erro da própria API: elemento `<errors>` na v1; na v2, as chaves de
    /// `operationMessages` unidas por `; `.
    pub api_errors: Option<String>,
    /// `operationMessages[]` da v2. Sempre vazio na v1.
    pub messages: Vec<V2Message>,
}

impl ApiError {
    pub(crate) fn new(
        status: u16,
        api: Api,
        method: impl Into<String>,
        url: impl Into<String>,
        response_body: String,
        messages: Vec<V2Message>,
    ) -> Self {
        let api_errors = if messages.is_empty() {
            extract_v1_errors(&response_body)
        } else {
            Some(messages.iter().map(|m| m.key.as_str()).collect::<Vec<_>>().join("; "))
        };
        Self { status, api, method: method.into(), url: url.into(), response_body, api_errors, messages }
    }

    pub fn kind(&self) -> ApiErrorKind {
        ApiErrorKind::from_status(self.status)
    }

    /// Só as chaves de [`messages`](Self::messages) — ex.: `field_required:accessRole`.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.messages.iter().map(|m| m.key.as_str())
    }

    /// A v2 devolve chaves estáveis com contexto após `:` (`resource_not_found:alternativeIdentifier=X`).
    /// `has_key("resource_not_found")` casa a chave exata e qualquer uma com esse prefixo seguido de `:`.
    pub fn has_key(&self, key: &str) -> bool {
        self.keys().any(|k| k == key || k.strip_prefix(key).is_some_and(|rest| rest.starts_with(':')))
    }

    fn detail(&self) -> Option<&'static str> {
        Some(match self.kind() {
            ApiErrorKind::Validation => "requisição malformada",
            ApiErrorKind::Auth if self.api == Api::V2 => "AppId/AppKey inválidos",
            ApiErrorKind::Auth => "apiKey inválida",
            ApiErrorKind::NotFound => "não encontrado",
            ApiErrorKind::RateLimited => "rate limit excedido",
            ApiErrorKind::NotEnabled => "entidade não habilitada para API neste ambiente",
            ApiErrorKind::Timeout => "timeout no servidor",
            ApiErrorKind::Other => return None,
        })
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "uMov.me API {}", self.status)?;
        if let Some(detail) = self.detail() {
            write!(f, " ({detail})")?;
        }
        write!(f, ": {} {}", self.method, self.url)?;
        if let Some(errors) = &self.api_errors {
            write!(f, " — {errors}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ApiError {}

/// Extrai a mensagem do envelope de erro da v1: `<result><errors>msg;</errors></result>`.
/// O endpoint de token usa `<error>` no singular — ambos são aceitos.
fn extract_v1_errors(body: &str) -> Option<String> {
    for tag in ["errors", "error"] {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        if let Some(start) = body.find(&open) {
            let rest = &body[start + open.len()..];
            if let Some(end) = rest.find(&close) {
                let text = rest[..end].trim();
                // Igual ao regex do TS (`[^<]*`): conteúdo com sub-elementos não conta.
                if !text.is_empty() && !text.contains('<') {
                    return Some(text.to_owned());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(key: &str) -> V2Message {
        V2Message { key: key.into(), value: String::new() }
    }

    #[test]
    fn classifica_por_status() {
        let e = |s| ApiError::new(s, Api::V1, "GET", "u", String::new(), vec![]).kind();
        assert_eq!(e(400), ApiErrorKind::Validation);
        assert_eq!(e(401), ApiErrorKind::Auth);
        assert_eq!(e(404), ApiErrorKind::NotFound);
        assert_eq!(e(429), ApiErrorKind::RateLimited);
        assert_eq!(e(501), ApiErrorKind::NotEnabled);
        assert_eq!(e(504), ApiErrorKind::Timeout);
        assert_eq!(e(500), ApiErrorKind::Other);
    }

    #[test]
    fn extrai_errors_da_v1() {
        let body = "<result><statusCode>400</statusCode><errors>alternativeIdentifierAlreadyInUse;</errors></result>";
        let e = ApiError::new(400, Api::V1, "POST", "https://x/***/agent.xml", body.into(), vec![]);
        assert_eq!(e.api_errors.as_deref(), Some("alternativeIdentifierAlreadyInUse;"));
        assert!(e.to_string().contains("(requisição malformada)"));
        assert!(e.to_string().ends_with("— alternativeIdentifierAlreadyInUse;"));
    }

    #[test]
    fn aceita_error_no_singular() {
        let e = ApiError::new(401, Api::V1, "POST", "u", "<result><error>bad</error></result>".into(), vec![]);
        assert_eq!(e.api_errors.as_deref(), Some("bad"));
    }

    #[test]
    fn has_key_casa_exato_e_prefixo() {
        let e = ApiError::new(
            400,
            Api::V2,
            "POST",
            "u",
            String::new(),
            vec![msg("field_required:accessRole"), msg("resource_not_found")],
        );
        assert_eq!(e.api_errors.as_deref(), Some("field_required:accessRole; resource_not_found"));
        assert!(e.has_key("field_required"));
        assert!(e.has_key("field_required:accessRole"));
        assert!(e.has_key("resource_not_found"));
        assert!(!e.has_key("field"));
        assert!(!e.has_key("resource_not"));
    }

    #[test]
    fn auth_v2_tem_mensagem_propria() {
        let e = ApiError::new(401, Api::V2, "POST", "u", String::new(), vec![]);
        assert!(e.to_string().contains("AppId/AppKey inválidos"));
    }
}
