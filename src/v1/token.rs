//! Obtenção do token da API v1 por login/senha (`POST /token.xml`).

use std::fmt;

use reqwest::header::CONTENT_TYPE;
use serde::Serialize;

use super::transport::DEFAULT_BASE_URL;
use super::xml::{parse_xml, serialize_entity};
use crate::error::{Api, ApiError};
use crate::util::encode::encode_component;
use crate::{Error, Result};

/// Credenciais do Center.
#[derive(Clone, Serialize)]
pub struct Credentials {
    pub login: String,
    pub password: String,
    /// Nome do ambiente uMov.me.
    pub domain: String,
}

impl Credentials {
    pub fn new(login: impl Into<String>, password: impl Into<String>, domain: impl Into<String>) -> Self {
        Self { login: login.into(), password: password.into(), domain: domain.into() }
    }
}

// Debug manual: a senha nunca aparece em `{:?}` (logs, panics).
impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("login", &self.login)
            .field("password", &"***")
            .field("domain", &self.domain)
            .finish()
    }
}

/// Recupera o token de API do ambiente (corpo `data=` form-encoded; token em `<result><message>`).
///
/// ATENÇÃO: regenerar o token no Center invalida o token recuperado aqui.
///
/// # Errors
///
/// Os [erros comuns](crate::Error#erros-comuns) de rede e resposta. Login, senha ou domínio recusados viram [`Error::Api`](crate::Error::Api).
pub async fn get_token(credentials: &Credentials) -> Result<String> {
    get_token_with(credentials, None, &crate::http::default_client()).await
}

pub(crate) async fn get_token_with(
    credentials: &Credentials,
    base_url: Option<&str>,
    client: &reqwest::Client,
) -> Result<String> {
    let base_url = base_url.unwrap_or(DEFAULT_BASE_URL).trim_end_matches('/');
    let url = format!("{base_url}/token.xml");
    let xml = serialize_entity("apiToken", credentials)?;

    let res = client
        .post(&url)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(format!("data={}", encode_component(&xml)))
        .send()
        .await
        .map_err(|e| Error::Network { method: "POST".into(), url: url.clone(), source: e.without_url() })?;
    let status = res.status();
    let text = res.text().await.map_err(|e| Error::Network {
        method: "POST".into(),
        url: url.clone(),
        source: e.without_url(),
    })?;

    if !status.is_success() {
        // Sem segredos aqui: a URL não tem token e o corpo de erro não ecoa credenciais.
        return Err(ApiError::new(status.as_u16(), Api::V1, "POST", url, text, vec![]).into());
    }
    let doc = parse_xml(&text)?;
    doc.get("result")
        .and_then(|r| r.get("message"))
        .and_then(|m| m.as_str())
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| Error::UnexpectedResponse("/token.xml sem <message> com o token".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_nao_mostra_a_senha() {
        let c = Credentials::new("ana", "segredo", "amb");
        assert!(!format!("{c:?}").contains("segredo"));
    }
}
