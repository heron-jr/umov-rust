//! Cadastros customizáveis (datasets), seus registros e campos customizáveis.

use std::sync::Arc;

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::util::encode::encode_component;
use crate::v2::transport::TransportV2;
use crate::v2::types::{V2Bool, V2CustomField, V2CustomFieldEntity, V2Ref, V2Result};
use crate::{EntityRef, Result};

// ---------- DTOs ----------

/// `CustomEntityDTO` (cadastro customizável / dataset) — `description` obrigatório na criação.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomEntity {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    /// Rótulo amigável do campo identificador alternativo.
    pub label_alternative_identifier: Option<String>,
    /// Rótulo amigável do campo descrição.
    pub label_description: Option<String>,
    pub block_editing: Option<V2Bool>,
    /// Copia os dados no processo de cópia de ambiente.
    pub copy_structure: Option<V2Bool>,
    pub send_mobile: Option<V2Bool>,
    pub structural: Option<V2Bool>,
    /// Controle interno.
    pub user_registry: Option<V2Bool>,
}

/// `CustomEntityDeletionCommand` — DELETE /internal/custom-entities/delete-all (só apaga datasets vazios).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomEntityDeletion {
    pub custom_entity_alt_ids: Vec<String>,
}

impl V2CustomEntityDeletion {
    pub fn new<I, S>(alt_ids: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self { custom_entity_alt_ids: alt_ids.into_iter().map(Into::into).collect() }
    }
}

/// `CustomEntityEntry` (registro do cadastro customizável) — identifique o dataset por
/// `custom_entity_id` ou `custom_entity_alt_id`.
///
/// ATENÇÃO (validado em 2026-10-29): `put`/`patch` por altId exigem `custom_entity_alt_id`
/// (ou `custom_entity_id`) no corpo mesmo assim — sem ele a API responde `custom_entity_required`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomEntityEntry {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub custom_entity_id: Option<i64>,
    pub custom_entity_alt_id: Option<String>,
    pub custom_fields: Option<Vec<V2CustomField>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2CustomFieldType {
    Alphanumeric,
    CustomEntityList,
    Date,
    Geocoordinate,
    Multimedia,
    Multivalued,
    Numeric,
    /// Grafia da API (`RECIEVER`).
    #[serde(rename = "PAYMENT_RECIEVER")]
    PaymentReceiver,
    Time,
}

/// Subtipo quando `type_field` é MULTIMEDIA ou CUSTOM_ENTITY_LIST.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2CustomFieldSubtype {
    MultimidiaAudio,
    MultimidiaImage,
    MultimidiaPdf,
    MultimidiaUrl,
    MultimidiaVideo,
    MultimidiaXml,
    MultipleList,
    SimpleList,
}

/// `Data object de todos os dados refrente ao campo customizavel` — /customField/entity/{entity}.
/// Obrigatórios na criação: `description`, `size`, `type_field`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomFieldDefinition {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub size: Option<i64>,
    pub type_field: Option<V2CustomFieldType>,
    pub subtype_field: Option<V2CustomFieldSubtype>,
    /// DATE: `yyyy-MM-dd`, `dd-MM-yyyy`, `yyyy/MM/dd` ou `dd/MM/yyyy` · TIME: `HH:mm`.
    pub default_value: Option<String>,
    pub mandatory: Option<bool>,
    pub editable_on_center: Option<bool>,
    /// Se bloqueado, não permite edição em ambiente gerado a partir deste.
    pub locked_edition: Option<bool>,
    pub show_filter: Option<bool>,
    /// Dataset dono do campo (entidade CUSTOM_ENTITY). Use `{ alternativeIdentifier }` — `{ id }`
    /// devolve 404 (validado em 2026-10-29).
    pub custom_entity: Option<V2Ref>,
    /// Campo lista simples/múltipla que tem como origem um dataset.
    pub custom_entity_list_reference: Option<V2Ref>,
}

// ---------- Recursos ----------

/// `/custom-entity`
#[derive(Debug, Clone)]
pub struct CustomEntities(Endpoint);

impl CustomEntities {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "custom-entity"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2CustomEntity) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2CustomEntity) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2CustomEntity) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// DELETE `/internal/custom-entities/delete-all` com corpo — só remove datasets sem registros.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn delete_all(&self, body: &V2CustomEntityDeletion) -> Result<V2Result> {
        self.0.t.delete_with_body("internal/custom-entities/delete-all", body).await
    }
}

/// `/custom-entity-entry`
#[derive(Debug, Clone)]
pub struct CustomEntityEntries(Endpoint);

impl CustomEntityEntries {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "custom-entity-entry"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2CustomEntityEntry) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// PUT `/custom-entity-entry` sem ref — cria ou substitui pelo `alternativeIdentifier` do corpo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn upsert(&self, body: &V2CustomEntityEntry) -> Result<V2Result> {
        self.0.t.put(self.0.path, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2CustomEntityEntry) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2CustomEntityEntry) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }

    /// DELETE `/custom-entity-entry/mixItem/{mixId}/{itemId}`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove_mix_item(&self, mix_id: i64, item_id: i64) -> Result<V2Result> {
        self.0.t.delete(&mix_item_path(mix_id, item_id)).await
    }
}

/// `/customField/entity/{entity}`
#[derive(Debug, Clone)]
pub struct CustomFields {
    t: Arc<TransportV2>,
}

impl CustomFields {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self { t: Arc::clone(t) }
    }

    /// POST `/customField/entity/{entity}`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, entity: V2CustomFieldEntity, body: &V2CustomFieldDefinition) -> Result<V2Result> {
        self.t.post(&field_path(entity), body).await
    }

    /// PATCH `/customField/entity/{entity}/alt-id/{altId}` — a spec só expõe por altId.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(
        &self,
        entity: V2CustomFieldEntity,
        alt_id: &str,
        body: &V2CustomFieldDefinition,
    ) -> Result<V2Result> {
        self.t.patch(&field_alt_path(entity, alt_id), body).await
    }
}

fn mix_item_path(mix_id: i64, item_id: i64) -> String {
    format!("custom-entity-entry/mixItem/{mix_id}/{item_id}")
}

fn field_path(entity: V2CustomFieldEntity) -> String {
    format!("customField/entity/{}", entity.as_str())
}

fn field_alt_path(entity: V2CustomFieldEntity, alt_id: &str) -> String {
    format!("{}/alt-id/{}", field_path(entity), encode_component(alt_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminhos_especiais() {
        assert_eq!(field_path(V2CustomFieldEntity::LocalItem), "customField/entity/LOCAL_ITEM");
        assert_eq!(
            field_alt_path(V2CustomFieldEntity::Task, "cor do carro"),
            "customField/entity/TASK/alt-id/cor%20do%20carro"
        );
        assert_eq!(mix_item_path(3, 4), "custom-entity-entry/mixItem/3/4");
    }

    #[test]
    fn enums_usam_a_grafia_da_api() {
        let body = V2CustomFieldDefinition {
            type_field: Some(V2CustomFieldType::PaymentReceiver),
            subtype_field: Some(V2CustomFieldSubtype::MultimidiaPdf),
            custom_entity_list_reference: Some(V2Ref::alt("DS")),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({
                "typeField": "PAYMENT_RECIEVER",
                "subtypeField": "MULTIMIDIA_PDF",
                "customEntityListReference": { "alternativeIdentifier": "DS" }
            })
        );
        assert_eq!(serde_json::to_string(&V2CustomFieldType::CustomEntityList).unwrap(), r#""CUSTOM_ENTITY_LIST""#);
    }

    #[test]
    fn dataset_e_exclusao_em_lote() {
        let body = V2CustomEntity { block_editing: Some(V2Bool::True), ..Default::default() };
        assert_eq!(serde_json::to_string(&body).unwrap(), r#"{"blockEditing":"TRUE"}"#);
        let del = V2CustomEntityDeletion::new(["A", "B"]);
        assert_eq!(serde_json::to_string(&del).unwrap(), r#"{"customEntityAltIds":["A","B"]}"#);
        let entry = V2CustomEntityEntry { custom_entity_alt_id: Some("DS".into()), ..Default::default() };
        assert_eq!(serde_json::to_string(&entry).unwrap(), r#"{"customEntityAltId":"DS"}"#);
    }
}
