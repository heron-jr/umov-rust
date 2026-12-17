//! Custom fields de um registro (`/{entidade}/{ref}/customField`).

use super::EntityCustomFields;
use crate::Result;
use crate::v1::types::CustomFieldValues;
use crate::v1::xml::serialize_entity;

/// Entidades documentadas como portadoras de custom fields. `Other` cobre as que a doc
/// (incompleta) não lista — valide contra o seu ambiente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomFieldOwner {
    Agent,
    ServiceLocal,
    Item,
    Schedule,
    ScheduleItem,
    ServiceLocalActivity,
    CustomEntityEntry,
    Other(String),
}

impl CustomFieldOwner {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Agent => "agent",
            Self::ServiceLocal => "serviceLocal",
            Self::Item => "item",
            Self::Schedule => "schedule",
            Self::ScheduleItem => "scheduleItem",
            Self::ServiceLocalActivity => "serviceLocalActivity",
            Self::CustomEntityEntry => "customEntityEntry",
            Self::Other(name) => name,
        }
    }
}

impl EntityCustomFields {
    /// Grava valores de custom fields do registro.
    ///
    /// ATENÇÃO: em campos multivalorados a API SUBSTITUI todos os valores existentes.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn set_values(&self, values: &CustomFieldValues) -> Result<()> {
        let xml = serialize_entity("customFields", values)?;
        self.transport.post(&format!("{}.xml", self.path), &xml).await?;
        Ok(())
    }
}
