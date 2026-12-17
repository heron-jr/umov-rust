//! Desserialização tolerante para respostas XML.
//!
//! No XML tudo é texto: o SDK já converte `id` em número e `active`/`mandatory`/`responsible`
//! em booleano, mas outros campos numéricos/booleanos chegam como string (`"1"`, `"true"`, `""`).
//! Estas funções aceitam as duas formas para que um valor inesperado não derrube a leitura
//! inteira do registro.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// `true`/`false`, `"true"`/`"false"`, `"1"`/`"0"`; vazio ou ausente → `None`.
pub(crate) fn opt_bool<'de, D: Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    Ok(match Option::<Value>::deserialize(d)? {
        Some(Value::Bool(b)) => Some(b),
        Some(Value::String(s)) => match s.trim() {
            "true" | "TRUE" | "1" => Some(true),
            "false" | "FALSE" | "0" => Some(false),
            _ => None,
        },
        Some(Value::Number(n)) => n.as_i64().map(|n| n != 0),
        _ => None,
    })
}

/// Número ou string numérica; vazio, ausente ou não numérico → `None`.
pub(crate) fn opt_i64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    Ok(match Option::<Value>::deserialize(d)? {
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(s)) => s.trim().parse().ok(),
        _ => None,
    })
}
