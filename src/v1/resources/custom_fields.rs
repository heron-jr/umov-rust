//! Custom fields de um registro (`/{entidade}/{ref}/customField`).

use serde_json::json;

use super::EntityCustomFields;
use crate::v1::types::{CustomFieldValue, CustomFieldValues};
use crate::v1::xml::serialize_entity;
use crate::{EntityRef, Error, Result};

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
    /// Grava vários valores de custom fields do registro de uma vez
    /// (`POST batch/{entidade}/{ref}/customFields.xml`). É a única operação de custom fields
    /// que aceita o registro por altId; validado contra a API real em 2026-12-18.
    ///
    /// ATENÇÃO: em campos multivalorados a API SUBSTITUI todos os valores existentes.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn set_values(&self, values: &CustomFieldValues) -> Result<()> {
        let xml = serialize_entity("customFields", values)?;
        // `path` é `{entidade}/{ref}/customField`; o batch troca o sufixo por `customFields`.
        let owner = self.path.strip_suffix("/customField").unwrap_or(&self.path);
        self.transport.post(&format!("batch/{owner}/customFields.xml"), &xml).await?;
        Ok(())
    }

    /// Grava o valor de UM custom field, endereçado por id interno (`set_value(12, …)`) ou
    /// alternativeIdentifier do campo (`set_value("regiao", …)`). Corpo enviado:
    /// `<customField><value>…</value></customField>` (multivalorado vira `a|b|c`).
    ///
    /// ATENÇÃO: em campos multivalorados a API SUBSTITUI todos os valores existentes.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`] se o registro foi informado por altId: a API só aceita o id
    ///   dele nesta rota (use o id, ou [`set_values`](Self::set_values), que aceita altId).
    pub async fn set_value(&self, field: impl Into<EntityRef>, value: impl Into<CustomFieldValue>) -> Result<()> {
        if matches!(self.parent, Some(EntityRef::AltId(_))) {
            return Err(Error::InvalidInput(
                "set_value exige o registro por id: a API não tem esta rota por altId (use o id, ou set_values)".into(),
            ));
        }
        let text = match value.into() {
            CustomFieldValue::Single(v) => v,
            CustomFieldValue::Multi(values) => values.join("|"),
        };
        let xml = serialize_entity("customField", &json!({ "value": text }))?;
        self.transport.post(&self.item_path(&field.into()), &xml).await?;
        Ok(())
    }
}
