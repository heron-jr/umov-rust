//! Parsers dos callbacks (webhooks) que a uMov.me envia ao fim da execução de tarefas.

use serde_json::Value;

use crate::v1::xml::parse_xml;
use crate::{Error, Result};

/// Callback XML de tarefas (configurado via custom field `callback` no Schedule).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallbackXmlPayload {
    /// alternativeIdentifier da tarefa.
    pub schedule_alternative_identifier: Option<String>,
    /// Ids dos históricos (activityHistory) recebidos.
    pub activity_history_ids: Vec<i64>,
}

/// Aceita XML cru ou o corpo form-encoded `data=...` que a uMov.me envia.
///
/// ```
/// let p = umov::webhook::parse_callback_xml(
///     r#"<Schedule><alternativeIdentifier>OS-1</alternativeIdentifier>
///        <activityHistories><activityHistory id="10"/></activityHistories></Schedule>"#,
/// ).unwrap();
/// assert_eq!(p.activity_history_ids, vec![10]);
/// ```
///
/// # Errors
///
/// - [`Error::UnexpectedResponse`] se o corpo não for XML válido.
/// - [`Error::InvalidInput`] se o XML não tiver o elemento `<Schedule>`.
pub fn parse_callback_xml(body: &str) -> Result<CallbackXmlPayload> {
    let owned;
    let xml = if body.trim_start().starts_with("data=") {
        owned = form_urlencoded::parse(body.trim_start().as_bytes())
            .find(|(k, _)| k == "data")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
        owned.as_str()
    } else {
        body
    };

    let doc = parse_xml(xml)?;
    let schedule = doc
        .get("Schedule")
        .and_then(Value::as_object)
        .ok_or_else(|| Error::InvalidInput("callback XML sem elemento <Schedule>".into()))?;

    let histories = schedule.get("activityHistories").and_then(|h| h.get("activityHistory"));
    let list: Vec<&Value> = match histories {
        None => vec![],
        Some(Value::Array(items)) => items.iter().collect(),
        Some(one) => vec![one],
    };
    Ok(CallbackXmlPayload {
        schedule_alternative_identifier: schedule
            .get("alternativeIdentifier")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        activity_history_ids: list
            .into_iter()
            .filter_map(|h| h.get("$id").and_then(Value::as_str).and_then(|id| id.parse().ok()))
            .collect(),
    })
}

/// Valor de um campo do callback JSON: número quando numérico, texto caso contrário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallbackValue {
    Number(i64),
    Text(String),
}

impl CallbackValue {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text(_) => None,
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        match value {
            Value::Null => None,
            Value::Number(n) => n.as_i64().map(Self::Number).or_else(|| Some(Self::Text(n.to_string()))),
            Value::String(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
                Some(s.parse().map_or_else(|_| Self::Text(s.clone()), Self::Number))
            }
            Value::String(s) => Some(Self::Text(s.clone())),
            other => Some(Self::Text(other.to_string())),
        }
    }
}

/// Callback JSON (configurado por atividade via Help Desk, HTTPS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallbackJsonPayload {
    pub history_id: CallbackValue,
    pub task_id: CallbackValue,
    pub client_id: CallbackValue,
    pub activity_id: CallbackValue,
}

/// # Errors
///
/// [`Error::InvalidInput`] se o corpo não for JSON válido ou faltar um campo obrigatório.
pub fn parse_callback_json(body: &str) -> Result<CallbackJsonPayload> {
    let doc: Value =
        serde_json::from_str(body).map_err(|e| Error::InvalidInput(format!("callback JSON inválido: {e}")))?;
    let field = |name: &str| {
        doc.get(name)
            .and_then(CallbackValue::from_json)
            .ok_or_else(|| Error::InvalidInput(format!("callback JSON sem o campo obrigatório '{name}'")))
    };
    Ok(CallbackJsonPayload {
        history_id: field("historyId")?,
        task_id: field("taskId")?,
        client_id: field("clientId")?,
        activity_id: field("activityId")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_form_encoded_e_varios_historicos() {
        let xml = r#"<Schedule><alternativeIdentifier>OS-1</alternativeIdentifier><activityHistories><activityHistory id="1"/><activityHistory id="2"/></activityHistories></Schedule>"#;
        let body = format!("data={}", crate::util::encode::encode_component(xml));
        let p = parse_callback_xml(&body).unwrap();
        assert_eq!(p.schedule_alternative_identifier.as_deref(), Some("OS-1"));
        assert_eq!(p.activity_history_ids, vec![1, 2]);
    }

    #[test]
    fn xml_sem_schedule_e_erro() {
        assert!(parse_callback_xml("<Outro/>").is_err());
    }

    #[test]
    fn json_normaliza_numeros() {
        let p = parse_callback_json(r#"{"historyId":"123","taskId":45,"clientId":"abc","activityId":"7"}"#).unwrap();
        assert_eq!(p.history_id, CallbackValue::Number(123));
        assert_eq!(p.task_id, CallbackValue::Number(45));
        assert_eq!(p.client_id, CallbackValue::Text("abc".into()));
        assert!(parse_callback_json(r#"{"historyId":1}"#).is_err());
    }
}
