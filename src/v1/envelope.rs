//! Interpretação das respostas XML da v1: lista, escrita e detalhe.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::xml::parse_xml;
use crate::{Error, Result};

/// Item de uma listagem: a API devolve só `id` + `link`; o detalhe vem via `get`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListStub {
    pub id: i64,
    pub link: String,
}

/// Uma página de listagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPage {
    /// Tamanho da PÁGINA recebida (não o total de registros — comportamento da API).
    pub size: usize,
    pub entries: Vec<ListStub>,
}

/// Resultado de um create/update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WriteResult {
    /// Presente em create e update por id.
    pub id: Option<i64>,
}

fn unexpected(msg: impl Into<String>) -> Error {
    Error::UnexpectedResponse(msg.into())
}

/// Um elemento que pode vir uma vez (objeto) ou várias (array).
fn one_or_many(value: Option<&Value>) -> Vec<&Value> {
    match value {
        None => vec![],
        Some(Value::Array(items)) => items.iter().collect(),
        Some(other) => vec![other],
    }
}

fn field<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key).and_then(Value::as_str)
}

pub(crate) fn parse_list_response(xml: &str) -> Result<ListPage> {
    let doc = parse_xml(xml)?;
    let result = doc.get("result").and_then(Value::as_object).ok_or_else(|| unexpected("lista sem <result>"))?;
    let entries_node = result.get("entries").and_then(Value::as_object);
    let entries = one_or_many(entries_node.and_then(|e| e.get("entry")))
        .into_iter()
        .map(|entry| {
            let obj = entry.as_object().ok_or_else(|| unexpected("<entry> sem atributos"))?;
            let id = field(obj, "$id")
                .and_then(|id| id.parse().ok())
                .ok_or_else(|| unexpected("<entry> sem id numérico"))?;
            Ok(ListStub { id, link: field(obj, "$link").unwrap_or_default().to_owned() })
        })
        .collect::<Result<Vec<_>>>()?;
    let size = field(result, "size").and_then(|s| s.parse().ok()).unwrap_or(entries.len());
    Ok(ListPage { size, entries })
}

pub(crate) fn parse_write_response(xml: &str) -> Result<WriteResult> {
    let doc = parse_xml(xml)?;
    let result = doc.get("result").and_then(Value::as_object);
    let id = result.and_then(|r| field(r, "resourceId"));
    // Update por alternativeIdentifier devolve resourceAlternativeId no lugar do id.
    let alt = result.and_then(|r| field(r, "resourceAlternativeId"));
    if id.is_none() && alt.is_none() {
        return Err(unexpected("escrita sem <resourceId>/<resourceAlternativeId>"));
    }
    Ok(WriteResult { id: id.and_then(|id| id.parse().ok()) })
}

/// Flags booleanas documentadas: só estas viram `bool`. Texto livre ("true" digitado num campo
/// qualquer) nunca é convertido.
const BOOLEAN_KEYS: [&str; 3] = ["active", "mandatory", "responsible"];

/// Coerção conservadora: chave `id` numérica → número; flags conhecidas → booleano.
fn coerce(value: Value, key: Option<&str>) -> Value {
    match value {
        Value::String(s) => {
            if key == Some("id") {
                if s.is_empty() {
                    return Value::Null;
                }
                if s.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(n) = s.parse::<i64>() {
                        return Value::from(n);
                    }
                }
            }
            if key.is_some_and(|k| BOOLEAN_KEYS.contains(&k)) {
                match s.as_str() {
                    "true" => return Value::Bool(true),
                    "false" => return Value::Bool(false),
                    _ => {}
                }
            }
            Value::String(s)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(|v| coerce(v, key)).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| {
                    let v = coerce(v, Some(&k));
                    (k, v)
                })
                .collect(),
        ),
        other => other,
    }
}

/// Lê o elemento raiz `<root>` como `T`.
pub(crate) fn parse_detail_response<T: DeserializeOwned>(xml: &str, root: &str) -> Result<T> {
    let mut doc = parse_xml(xml)?;
    let node = doc.remove(root).ok_or_else(|| unexpected(format!("resposta sem raiz <{root}>")))?;
    serde_json::from_value(coerce(node, None))
        .map_err(|e| unexpected(format!("<{root}> não corresponde ao tipo esperado: {e}")))
}

/// Lê o documento inteiro, sem coerção (shapes não documentados: roteirizador, auditoria…).
pub(crate) fn parse_document(xml: &str) -> Result<Map<String, Value>> {
    parse_xml(xml)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lista_com_uma_e_varias_entradas() {
        let one =
            parse_list_response(r#"<result><size>1</size><entries><entry id="5" link="/x/5.xml"/></entries></result>"#)
                .unwrap();
        assert_eq!(one, ListPage { size: 1, entries: vec![ListStub { id: 5, link: "/x/5.xml".into() }] });

        let many =
            parse_list_response(r#"<result><size>2</size><entries><entry id="1"/><entry id="2"/></entries></result>"#)
                .unwrap();
        assert_eq!(many.entries.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2]);

        let empty = parse_list_response("<result><size>0</size><entries/></result>").unwrap();
        assert!(empty.entries.is_empty());
    }

    #[test]
    fn escrita_aceita_id_ou_alt_id() {
        let created =
            parse_write_response("<result><resourceName>agent</resourceName><resourceId>9</resourceId></result>")
                .unwrap();
        assert_eq!(created.id, Some(9));
        let by_alt = parse_write_response("<result><resourceAlternativeId>X</resourceAlternativeId></result>").unwrap();
        assert_eq!(by_alt.id, None);
        assert!(parse_write_response("<result/>").is_err());
    }

    #[test]
    fn coercao_e_conservadora() {
        let v = coerce(
            json!({ "id": "12", "active": "true", "description": "true", "agent": { "id": "3", "responsible": "false" }, "x": { "id": "" } }),
            None,
        );
        assert_eq!(
            v,
            json!({ "id": 12, "active": true, "description": "true", "agent": { "id": 3, "responsible": false }, "x": { "id": null } })
        );
    }
}
