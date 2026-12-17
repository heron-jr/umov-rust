//! Itens, subgrupos e informações adicionais de item.

use std::sync::Arc;

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::v2::transport::TransportV2;
use crate::v2::types::{V2CustomField, V2Image, V2Ref, V2Result};
use crate::{EntityRef, Result};

// ---------- DTOs ----------

/// `Data object de dados do item` — POST|PUT /item, PUT|PATCH /item/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Item {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub item_category: Option<V2Ref>,
    pub sub_group: Option<V2Ref>,
    pub image: Option<V2Image>,
    pub custom_fields: Option<Vec<V2CustomField>>,
    pub show_in_center_web: Option<bool>,
    /// Tags do item (string única, como na spec).
    pub tags: Option<String>,
}

/// `Data object de dados do subgroup` — POST /subgroup, PUT|PATCH /subgroup/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2SubGroup {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub group: Option<V2Ref>,
    pub image: Option<V2Image>,
    pub order_view: Option<i64>,
    pub show_in_center_web: Option<bool>,
}

/// `AditionalInfoItemRequest` — todos obrigatórios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2AdditionalInfoItem {
    pub active: bool,
    /// 1–200 caracteres.
    pub featured_info: String,
    pub item_id: i64,
    pub section_id: i64,
    pub service_local_id: i64,
}

impl V2AdditionalInfoItem {
    pub fn new(
        active: bool,
        featured_info: impl Into<String>,
        item_id: i64,
        section_id: i64,
        service_local_id: i64,
    ) -> Self {
        Self { active, featured_info: featured_info.into(), item_id, section_id, service_local_id }
    }
}

// ---------- Recursos ----------

/// `/item`
#[derive(Debug, Clone)]
pub struct Items(Endpoint);

impl Items {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "item"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Item) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// PUT `/item` sem ref — cria ou atualiza pelo `alternativeIdentifier` do corpo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn upsert(&self, body: &V2Item) -> Result<V2Result> {
        self.0.t.put(self.0.path, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Item) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Item) -> Result<V2Result> {
        self.0.patch(r, body).await
    }
}

/// `/subgroup`
#[derive(Debug, Clone)]
pub struct SubGroups(Endpoint);

impl SubGroups {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "subgroup"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2SubGroup) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2SubGroup) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2SubGroup) -> Result<V2Result> {
        self.0.patch(r, body).await
    }
}

/// `/aditional-info-items` — grafia da API.
#[derive(Debug, Clone)]
pub struct AdditionalInfoItems(Endpoint);

impl AdditionalInfoItems {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "aditional-info-items"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2AdditionalInfoItem) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// Só por id interno na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, id: i64, body: &V2AdditionalInfoItem) -> Result<V2Result> {
        self.0.t.put(&self.0.at_id(id), body).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_adicional_tem_todos_os_campos() {
        let body = V2AdditionalInfoItem::new(true, "Destaque", 1, 2, 3);
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({
                "active": true, "featuredInfo": "Destaque", "itemId": 1, "sectionId": 2, "serviceLocalId": 3
            })
        );
    }

    #[test]
    fn item_usa_os_nomes_da_spec() {
        let body = V2Item {
            sub_group: Some(V2Ref::id(7)),
            show_in_center_web: Some(false),
            tags: Some("a,b".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({ "subGroup": { "id": 7 }, "showInCenterWeb": false, "tags": "a,b" })
        );
    }
}
