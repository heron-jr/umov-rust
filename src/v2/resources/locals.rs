//! Locais de atendimento, tipos, grupos, classificações e tags.

use std::sync::Arc;

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::v2::link::{BodyLink, Link};
use crate::v2::transport::TransportV2;
use crate::v2::types::{
    V2Bool, V2Contact, V2CustomField, V2CustomFieldEntity, V2Document, V2Image, V2LocalAddress, V2Ref, V2Result,
};
use crate::{EntityRef, Result};

// ---------- DTOs ----------

/// `Contrato referente ao local de atendimento no umov.me` — POST /locals, PUT|PATCH /locals/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Local {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    /// Razão social.
    pub corporate_name: Option<String>,
    pub observation: Option<String>,
    /// Complemento do logradouro (nome `complemento` como na spec).
    pub complemento: Option<String>,
    /// Tempo médio de atendimento (minutos).
    pub average_service_time: Option<i64>,
    /// Frequência de atendimento planejada (em 1 semana).
    pub planned_attendance_frequency: Option<i64>,
    /// '0' novo · '1' exportado · '2' exportado e alterado.
    pub export_status: Option<String>,
    pub accountable: Option<V2Ref>,
    pub classification: Option<V2Ref>,
    pub group: Option<V2Ref>,
    pub team: Option<V2Ref>,
    /// Tipo do local (campo `type` na spec).
    #[serde(rename = "type")]
    pub local_type: Option<V2Ref>,
    pub activities: Option<Vec<V2Ref>>,
    pub address: Option<V2LocalAddress>,
    #[serde(rename = "contactDTO")]
    pub contact: Option<V2Contact>,
    pub image: Option<V2Image>,
    pub custom_fields: Option<Vec<V2CustomField>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2LocalFilter {
    Destination,
    Origin,
    OriginAndDestination,
}

/// `Contrato referente ao tipo de local no umov.me` — `description` e `local_filter` obrigatórios na criação.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2LocalType {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<V2Bool>,
    pub local_filter: Option<V2LocalFilter>,
}

/// `Contrato referente à entidade Tag no umov.me` — `entity` obrigatório na criação.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Tag {
    pub entity: Option<V2CustomFieldEntity>,
    pub alternative_identifier: Option<String>,
    pub text: Option<String>,
    pub active: Option<V2Bool>,
    pub allow_filter: Option<V2Bool>,
    pub show_card: Option<V2Bool>,
    /// Hex (ex.: `#FFFFFF`).
    pub background_color: Option<String>,
    /// Hex (ex.: `#000000`).
    pub font_color: Option<String>,
    pub display_order: Option<i64>,
}

/// `Contrato referente ao vinculo entre local e tag` — PATCH /locals/{ref}/tag/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2LocalTagLink {
    pub local: Option<V2Ref>,
    pub tag: Option<V2Ref>,
}

/// `CustomFieldLocalItemDTO` — PATCH /locals/{ref}/item/{ref}/custom-field/{ref}.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2LocalItemCustomField {
    pub custom_field: V2CustomField,
}

impl V2LocalItemCustomField {
    pub fn new(custom_field: V2CustomField) -> Self {
        Self { custom_field }
    }
}

/// A spec não documenta o corpo do POST/PATCH `/locals/{ref}/activity/{ref}` — livre.
pub type V2LocalActivityPatch = V2Document;

// ---------- Recursos ----------

/// `/locals`
#[derive(Debug, Clone)]
pub struct Locals(Endpoint);

impl Locals {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "locals"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Local) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Local) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Local) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// `/locals/{ref}/activity/{ref}` — refs do mesmo tipo (id/id ou altId/altId).
    pub fn activities(&self) -> BodyLink<V2LocalActivityPatch> {
        BodyLink::new(&self.0.t, "locals", "activity")
    }

    /// `/locals/{ref}/item/{ref}` — refs do mesmo tipo.
    pub fn items(&self) -> LocalItems {
        LocalItems { t: Arc::clone(&self.0.t), link: Link::new(&self.0.t, "locals", "item") }
    }

    /// `/locals/{ref}/tag/{ref}` — refs do mesmo tipo. A spec documenta `add` sem corpo
    /// (passe `None`), `remove` e `patch` com [`V2LocalTagLink`].
    pub fn tags(&self) -> BodyLink<V2LocalTagLink> {
        BodyLink::new(&self.0.t, "locals", "tag")
    }
}

/// `/locals/{ref}/item/{ref}` — refs do mesmo tipo.
#[derive(Debug, Clone)]
pub struct LocalItems {
    t: Arc<TransportV2>,
    link: Link,
}

impl LocalItems {
    /// POST `/locals/{ref}/item/{ref}`
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, local: impl Into<EntityRef>, item: impl Into<EntityRef>) -> Result<V2Result> {
        self.link.add(local, item).await
    }

    /// DELETE `/locals/{ref}/item/{ref}`
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, local: impl Into<EntityRef>, item: impl Into<EntityRef>) -> Result<V2Result> {
        self.link.remove(local, item).await
    }

    /// PATCH `/locals/{ref}/item/{ref}/custom-field/{ref}` — as três refs do mesmo tipo.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn patch_custom_field(
        &self,
        local: impl Into<EntityRef>,
        item: impl Into<EntityRef>,
        field: impl Into<EntityRef>,
        body: &V2LocalItemCustomField,
    ) -> Result<V2Result> {
        let path = item_custom_field_path(&local.into(), &item.into(), &field.into())?;
        self.t.patch(&path, body).await
    }
}

fn item_custom_field_path(local: &EntityRef, item: &EntityRef, field: &EntityRef) -> Result<String> {
    local.ensure_same_kind(item, "locals/item")?;
    item.ensure_same_kind(field, "locals/item/custom-field")?;
    Ok(format!("locals/{}/item/{}/custom-field/{}", local.v2_path(), item.v2_path(), field.v2_path()))
}

/// `/localTypes`
#[derive(Debug, Clone)]
pub struct LocalTypes(Endpoint);

impl LocalTypes {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "localTypes"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2LocalType) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2LocalType) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }
}

/// `/localGroups`
#[derive(Debug, Clone)]
pub struct LocalGroups(Endpoint);

impl LocalGroups {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "localGroups"))
    }

    /// Só por id interno na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, id: i64) -> Result<V2Result> {
        self.0.t.delete(&self.0.at_id(id)).await
    }
}

/// `/localClassifications`
#[derive(Debug, Clone)]
pub struct LocalClassifications(Endpoint);

impl LocalClassifications {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "localClassifications"))
    }

    /// Só por id interno na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, id: i64) -> Result<V2Result> {
        self.0.t.delete(&self.0.at_id(id)).await
    }
}

/// `/tags`
#[derive(Debug, Clone)]
pub struct Tags(Endpoint);

impl Tags {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "tags"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Tag) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Tag) -> Result<V2Result> {
        self.0.patch(r, body).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn local_usa_os_nomes_da_spec() {
        let body = V2Local {
            complemento: Some("Sala 2".into()),
            local_type: Some(V2Ref::alt("LOJA")),
            contact: Some(V2Contact { email: Some("a@b.c".into()), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({
                "complemento": "Sala 2",
                "type": { "alternativeIdentifier": "LOJA" },
                "contactDTO": { "email": "a@b.c" }
            })
        );
    }

    #[test]
    fn tipo_e_tag_usam_enums_da_api() {
        let tipo = V2LocalType {
            local_filter: Some(V2LocalFilter::OriginAndDestination),
            active: Some(V2Bool::True),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_string(&tipo).unwrap(),
            r#"{"active":"TRUE","localFilter":"ORIGIN_AND_DESTINATION"}"#
        );
        let tag = V2Tag {
            entity: Some(V2CustomFieldEntity::ServiceLocal),
            show_card: Some(V2Bool::False),
            ..Default::default()
        };
        assert_eq!(serde_json::to_string(&tag).unwrap(), r#"{"entity":"SERVICE_LOCAL","showCard":"FALSE"}"#);
    }

    #[test]
    fn custom_field_do_item_do_local() {
        let body =
            V2LocalItemCustomField::new(V2CustomField { id: Some(5), value: Some("x".into()), ..Default::default() });
        assert_eq!(serde_json::to_string(&body).unwrap(), r#"{"customField":{"id":5,"value":"x"}}"#);

        let by_id = item_custom_field_path(&EntityRef::from(1), &EntityRef::from(2), &EntityRef::from(3)).unwrap();
        assert_eq!(by_id, "locals/1/item/2/custom-field/3");
        let by_alt = item_custom_field_path(&"L".into(), &"I".into(), &"C F".into()).unwrap();
        assert_eq!(by_alt, "locals/alt-id/L/item/alt-id/I/custom-field/alt-id/C%20F");
    }

    #[test]
    fn custom_field_do_item_recusa_forma_mista() {
        let mixed = item_custom_field_path(&EntityRef::from(1), &EntityRef::from(2), &EntityRef::from("C"));
        assert!(matches!(mixed, Err(Error::InvalidInput(_))));
        let mixed = item_custom_field_path(&EntityRef::from("L"), &EntityRef::from(2), &EntityRef::from(3));
        assert!(matches!(mixed, Err(Error::InvalidInput(_))));
    }
}
