//! Referências a registros da uMov.me.
//!
//! Toda entidade pode ser endereçada pelo **id interno** (número) ou pelo
//! **alternativeIdentifier** (texto, o "altId"). Em TS isso era a união
//! `number | string | { id } | { altId }`; em Rust vira um `enum` com conversões `From`, então
//! qualquer método que recebe `impl Into<EntityRef>` aceita `42`, `"OS-123"` ou `String`.

use serde::Serialize;

use crate::Error;
use crate::util::encode::encode_component;

/// Endereça um registro no **path** da requisição.
///
/// ```
/// use umov::EntityRef;
/// assert_eq!(EntityRef::from(42), EntityRef::Id(42));
/// assert_eq!(EntityRef::from("OS-1"), EntityRef::AltId("OS-1".into()));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityRef {
    /// Id interno → `/recurso/{id}`.
    Id(i64),
    /// alternativeIdentifier → `/recurso/alternativeIdentifier/{alt}` (v1) ou `/recurso/alt-id/{alt}` (v2).
    AltId(String),
}

impl EntityRef {
    pub fn id(id: i64) -> Self {
        Self::Id(id)
    }

    pub fn alt(alt_id: impl Into<String>) -> Self {
        Self::AltId(alt_id.into())
    }

    pub fn is_alt(&self) -> bool {
        matches!(self, Self::AltId(_))
    }

    /// Valor cru (id ou altId), sem prefixo nem encoding.
    pub fn raw_value(&self) -> String {
        match self {
            Self::Id(id) => id.to_string(),
            Self::AltId(alt) => alt.clone(),
        }
    }

    /// Valor cru percent-encodado, para posições de path sem prefixo.
    pub(crate) fn encoded_value(&self) -> String {
        match self {
            Self::Id(id) => id.to_string(),
            Self::AltId(alt) => encode_component(alt),
        }
    }

    /// Segmento de path da v1: `{id}` ou `alternativeIdentifier/{alt}`.
    pub(crate) fn v1_path(&self) -> String {
        match self {
            Self::Id(id) => id.to_string(),
            Self::AltId(alt) => format!("alternativeIdentifier/{}", encode_component(alt)),
        }
    }

    /// Segmento de path da v2: `{id}` ou `alt-id/{alt}`.
    pub(crate) fn v2_path(&self) -> String {
        match self {
            Self::Id(id) => id.to_string(),
            Self::AltId(alt) => format!("alt-id/{}", encode_component(alt)),
        }
    }

    /// Vínculos da v2 exigem o MESMO tipo de referência nos dois lados
    /// (`/tasks/{id}/activity/{id}` ou `/tasks/alt-id/{a}/activity/alt-id/{b}`).
    pub(crate) fn ensure_same_kind(&self, other: &EntityRef, context: &str) -> Result<(), Error> {
        if self.is_alt() == other.is_alt() {
            Ok(())
        } else {
            Err(Error::InvalidInput(format!(
                "{context}: as duas referências precisam ser do mesmo tipo (ambas id ou ambas altId) — \
                 a API v2 não aceita forma mista"
            )))
        }
    }
}

// Implementamos `From` para os inteiros mais comuns: sem isso, um literal como `get(42)` não
// compilaria (o compilador assume `i32` para literais sem tipo).
macro_rules! entity_ref_from_int {
    ($($t:ty),*) => {$(
        impl From<$t> for EntityRef {
            fn from(id: $t) -> Self {
                Self::Id(i64::from(id))
            }
        }
    )*};
}
entity_ref_from_int!(i32, i64, u32);

impl From<&str> for EntityRef {
    fn from(alt: &str) -> Self {
        Self::AltId(alt.to_owned())
    }
}

impl From<String> for EntityRef {
    fn from(alt: String) -> Self {
        Self::AltId(alt)
    }
}

impl From<&String> for EntityRef {
    fn from(alt: &String) -> Self {
        Self::AltId(alt.clone())
    }
}

impl From<&EntityRef> for EntityRef {
    fn from(r: &EntityRef) -> Self {
        r.clone()
    }
}

/// Referência a uma entidade relacionada **dentro de um payload** (ex.: o `agent` de uma tarefa).
/// Serializa como `{ "id": 1 }` ou `{ "alternativeIdentifier": "x" }`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(untagged)]
pub enum RelationRef {
    Id {
        id: i64,
    },
    AltId {
        #[serde(rename = "alternativeIdentifier")]
        alternative_identifier: String,
    },
}

impl RelationRef {
    pub fn id(id: i64) -> Self {
        Self::Id { id }
    }

    pub fn alt(alt_id: impl Into<String>) -> Self {
        Self::AltId { alternative_identifier: alt_id.into() }
    }
}

impl From<i64> for RelationRef {
    fn from(id: i64) -> Self {
        Self::id(id)
    }
}

impl From<i32> for RelationRef {
    fn from(id: i32) -> Self {
        Self::id(i64::from(id))
    }
}

impl From<&str> for RelationRef {
    fn from(alt: &str) -> Self {
        Self::alt(alt)
    }
}

impl From<String> for RelationRef {
    fn from(alt: String) -> Self {
        Self::alt(alt)
    }
}

impl From<EntityRef> for RelationRef {
    fn from(r: EntityRef) -> Self {
        match r {
            EntityRef::Id(id) => Self::Id { id },
            EntityRef::AltId(alt) => Self::AltId { alternative_identifier: alt },
        }
    }
}

/// Relação que a API só aceita por id interno: `{ "id": 1 }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct IdRef {
    pub id: i64,
}

impl From<i64> for IdRef {
    fn from(id: i64) -> Self {
        Self { id }
    }
}

/// Relação que a API só aceita por alternativeIdentifier: `{ "alternativeIdentifier": "x" }`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct AltIdRef {
    #[serde(rename = "alternativeIdentifier")]
    pub alternative_identifier: String,
}

impl From<&str> for AltIdRef {
    fn from(alt: &str) -> Self {
        Self { alternative_identifier: alt.to_owned() }
    }
}

impl From<String> for AltIdRef {
    fn from(alt: String) -> Self {
        Self { alternative_identifier: alt }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_v1_e_v2() {
        assert_eq!(EntityRef::from(42).v1_path(), "42");
        assert_eq!(EntityRef::from("OS 1/2").v1_path(), "alternativeIdentifier/OS%201%2F2");
        assert_eq!(EntityRef::from(42).v2_path(), "42");
        assert_eq!(EntityRef::from("a b").v2_path(), "alt-id/a%20b");
    }

    #[test]
    fn relation_ref_serializa_no_formato_da_api() {
        assert_eq!(serde_json::to_string(&RelationRef::id(1)).unwrap(), r#"{"id":1}"#);
        assert_eq!(serde_json::to_string(&RelationRef::from("X")).unwrap(), r#"{"alternativeIdentifier":"X"}"#);
    }

    #[test]
    fn mesma_forma_nos_vinculos() {
        let a = EntityRef::from(1);
        assert!(a.ensure_same_kind(&EntityRef::from(2), "x").is_ok());
        assert!(matches!(a.ensure_same_kind(&EntityRef::from("b"), "x"), Err(Error::InvalidInput(_))));
    }
}
