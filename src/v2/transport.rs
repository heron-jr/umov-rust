//! Transporte da API 2.0: JSON com headers `AppId`/`AppKey`.

use reqwest::Method;
use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderValue};
use reqwest::multipart::{Form, Part};
use serde::Serialize;
use serde_json::Value;

use super::types::{V2MediaUpload, V2Message, V2Result};
use crate::error::{Api, ApiError};
use crate::http::{Http, HttpOptions};
use crate::util::encode::ensure_no_dot_segments;
use crate::{Error, Result};

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.umov.me/v2";

/// Verbos da API 2.0 (a especificação não tem nenhuma operação GET).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2Method {
    Post,
    Put,
    Patch,
    Delete,
}

impl V2Method {
    fn as_reqwest(self) -> Method {
        match self {
            Self::Post => Method::POST,
            Self::Put => Method::PUT,
            Self::Patch => Method::PATCH,
            Self::Delete => Method::DELETE,
        }
    }
}

/// Corpo de uma requisição v2.
pub(crate) enum Body {
    /// Sem corpo explícito: POST/PUT/PATCH mandam `{}` (sem corpo a API responde 400
    /// "bad body message"); DELETE vai vazio.
    None,
    Json(Value),
    Multipart(V2MediaUpload),
}

/// Transporte da API 2.0. Exposto para chamar rotas que ainda não têm wrapper no SDK.
pub struct TransportV2 {
    http: Http,
    base_url: String,
    app_id: String,
    app_key: String,
}

impl std::fmt::Debug for TransportV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransportV2")
            .field("base_url", &self.base_url)
            .field("app_id", &self.app_id)
            .finish_non_exhaustive()
    }
}

impl TransportV2 {
    pub(crate) fn new(app_id: String, app_key: String, base_url: Option<String>, http: &HttpOptions) -> Self {
        let base_url = base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        Self { http: Http::new(http), base_url: base_url.trim_end_matches('/').to_owned(), app_id, app_key }
    }

    /// A AppKey nunca aparece em logs nem em erros (não vai na URL, mas a redação é defensiva).
    fn redact(&self, text: &str) -> String {
        text.replace(self.app_key.as_str(), "***")
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn post<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<V2Result> {
        self.send(V2Method::Post, path, Body::Json(to_json(body)?)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<V2Result> {
        self.send(V2Method::Put, path, Body::Json(to_json(body)?)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<V2Result> {
        self.send(V2Method::Patch, path, Body::Json(to_json(body)?)).await
    }

    /// DELETE sem corpo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn delete(&self, path: &str) -> Result<V2Result> {
        self.send(V2Method::Delete, path, Body::None).await
    }

    /// DELETE com corpo (rotas como `delete-all` e `activities/default`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn delete_with_body<B: Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<V2Result> {
        self.send(V2Method::Delete, path, Body::Json(to_json(body)?)).await
    }

    /// Requisição sem corpo explícito (`{}` em POST/PUT/PATCH).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn request_empty(&self, method: V2Method, path: &str) -> Result<V2Result> {
        self.send(method, path, Body::None).await
    }

    pub(crate) async fn send(&self, method: V2Method, path: &str, body: Body) -> Result<V2Result> {
        ensure_no_dot_segments(path)?;
        // Sensível: o valor não aparece no `Debug` da requisição nem de headers do reqwest.
        let mut app_key = HeaderValue::from_str(&self.app_key)
            .map_err(|_| Error::Config("app_key contém caracteres inválidos para um header HTTP".into()))?;
        app_key.set_sensitive(true);
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let http_method = method.as_reqwest();
        let json = match &body {
            Body::Json(value) => Some(serde_json::to_vec(value).map_err(|e| Error::InvalidInput(e.to_string()))?),
            Body::None if method != V2Method::Delete => Some(b"{}".to_vec()),
            _ => None,
        };

        let raw = self
            .http
            .execute(&http_method, &url, || {
                let req = self
                    .http
                    .client
                    .request(http_method.clone(), &url)
                    .header("AppId", &self.app_id)
                    .header("AppKey", app_key.clone())
                    .header(ACCEPT, "application/json");
                match (&body, &json) {
                    // multipart: o reqwest define o boundary no Content-Type.
                    (Body::Multipart(upload), _) => req.multipart(media_form(upload)),
                    (_, Some(bytes)) => req.header(CONTENT_TYPE, "application/json").body(bytes.clone()),
                    _ => req,
                }
            })
            .await?;

        let status = raw.status.as_u16();
        let envelope = parse_v2_envelope(status, &raw.body);
        // Algumas rotas (ex.: PATCH /tasks/prioritize) respondem HTTP 200 com `code: 400` no
        // envelope (validado em 2026-10-29). O código do envelope manda.
        let error_status = if raw.status.is_success() { envelope.code } else { status };
        // Fora de 2xx é sempre erro, inclusive 3xx: o cliente padrão não segue redirects, e uma
        // escrita respondida com redirect não foi gravada.
        if !raw.status.is_success() || error_status >= 400 {
            if raw.status.is_success() {
                tracing::warn!(
                    method = http_method.as_str(),
                    url,
                    status = error_status,
                    "uMov.me: erro no envelope v2"
                );
            }
            return Err(ApiError::new(
                error_status,
                Api::V2,
                http_method.as_str(),
                url,
                self.redact(&raw.body),
                envelope.messages,
            )
            .into());
        }
        Ok(envelope)
    }
}

fn to_json<B: Serialize + ?Sized>(body: &B) -> Result<Value> {
    serde_json::to_value(body).map_err(|e| Error::InvalidInput(format!("corpo não serializável: {e}")))
}

fn media_form(upload: &V2MediaUpload) -> Form {
    let filename = upload.filename.clone().unwrap_or_else(|| "blob".to_owned());
    let mut form = Form::new().part("file", Part::bytes(upload.file.clone()).file_name(filename));
    if let Some(description) = &upload.description {
        form = form.text("description", description.clone());
    }
    if let Some(kind) = &upload.media_type {
        form = form.text("type", kind.clone());
    }
    form
}

/// Normaliza o envelope `ApiReturn { code, id, operationMessages }`.
/// Corpo vazio é sucesso sem dados; corpo não-JSON é preservado em `raw`.
pub(crate) fn parse_v2_envelope(status: u16, text: &str) -> V2Result {
    let empty = V2Result { code: status, id: None, raw_id: None, messages: vec![], raw: None };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return empty;
    }
    let Ok(Value::Object(doc)) = serde_json::from_str::<Value>(trimmed) else {
        return V2Result { raw: Some(text.to_owned()), ..empty };
    };

    let messages = doc
        .get("operationMessages")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_object)
                .map(|m| V2Message { key: value_text(m.get("key")), value: value_text(m.get("value")) })
                .collect()
        })
        .unwrap_or_default();
    let code = doc.get("code").and_then(Value::as_u64).and_then(|c| u16::try_from(c).ok()).unwrap_or(status);
    let raw_id = doc.get("id").filter(|v| !v.is_null()).map(|v| value_text(Some(v)));
    let id = raw_id
        .as_deref()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse().ok());
    V2Result { code, id, raw_id, messages, raw: None }
}

fn value_text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_completo() {
        let r =
            parse_v2_envelope(200, r#"{"code":200,"id":123,"operationMessages":[{"key":"ok","value":"Tudo certo"}]}"#);
        assert_eq!((r.code, r.id, r.raw_id.as_deref()), (200, Some(123), Some("123")));
        assert_eq!(r.messages, vec![V2Message { key: "ok".into(), value: "Tudo certo".into() }]);
    }

    #[test]
    fn envelope_vazio_ou_invalido() {
        let empty = parse_v2_envelope(204, "  ");
        assert_eq!((empty.code, empty.raw), (204, None));
        let html = parse_v2_envelope(502, "<html>bad gateway</html>");
        assert_eq!(html.raw.as_deref(), Some("<html>bad gateway</html>"));
    }

    #[test]
    fn id_nao_numerico_fica_so_em_raw_id() {
        let r = parse_v2_envelope(200, r#"{"code":200,"id":"abc-1"}"#);
        assert_eq!((r.id, r.raw_id.as_deref()), (None, Some("abc-1")));
    }
}
