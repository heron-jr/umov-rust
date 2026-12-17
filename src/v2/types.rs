//! Tipos compartilhados da API 2.0.
//!
//! Os nomes mantêm o prefixo `V2` do SDK TypeScript: no uso típico (ler pela v1, escrever pela
//! v2) os dois `Agent` convivem no mesmo arquivo, e o prefixo deixa claro qual é qual.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_with::skip_serializing_none;

pub use crate::RelationRef as V2Ref;

/// `operationMessages[]` do envelope: `key` é a chave estável de negócio, `value` a mensagem traduzida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2Message {
    pub key: String,
    pub value: String,
}

/// Envelope `ApiReturn` da v2, já normalizado.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct V2Result {
    pub code: u16,
    /// Id do recurso criado/afetado, quando a API devolve um valor numérico.
    pub id: Option<i64>,
    /// Id cru como veio da API, para os casos não numéricos.
    pub raw_id: Option<String>,
    pub messages: Vec<V2Message>,
    /// Corpo original quando a resposta não é JSON.
    pub raw: Option<String>,
}

/// Alguns DTOs da v2 usam enum string no lugar de booleano (`"TRUE"`/`"FALSE"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum V2Bool {
    True,
    False,
}

impl From<bool> for V2Bool {
    fn from(b: bool) -> Self {
        if b { Self::True } else { Self::False }
    }
}

/// `Dados de uma imagem`: id de mídia existente OU url para importar.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct V2Image {
    pub id: Option<String>,
    pub url: Option<String>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomFieldValue {
    pub custom_field_value_id: Option<i64>,
    pub value: Option<String>,
    pub internal_value: Option<String>,
    pub external_value: Option<String>,
}

/// `Campo customizável` da v2 (array, não mapa). Identifique o campo por `alternative_identifier` ou `id`.
/// - simples: `value`
/// - lista (cadastro customizável): `internal_value` + `external_value`
/// - multivalorado: `values`
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2CustomField {
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub value: Option<String>,
    pub internal_value: Option<String>,
    pub external_value: Option<String>,
    pub values: Option<Vec<V2CustomFieldValue>>,
}

/// Ponte para quem usa o estilo v1 (`campo → valor`): converte um mapa em `Vec<V2CustomField>`.
/// Valor simples → `{ alternativeIdentifier, value }`; lista → `{ alternativeIdentifier, values: [{ internalValue }] }`.
pub fn custom_fields_from_map(map: &crate::v1::types::CustomFieldValues) -> Vec<V2CustomField> {
    use crate::v1::types::CustomFieldValue;
    map.iter()
        .map(|(alt, value)| match value {
            CustomFieldValue::Single(v) => V2CustomField {
                alternative_identifier: Some(alt.clone()),
                value: Some(v.clone()),
                ..Default::default()
            },
            CustomFieldValue::Multi(vs) => V2CustomField {
                alternative_identifier: Some(alt.clone()),
                values: Some(
                    vs.iter()
                        .map(|v| V2CustomFieldValue { internal_value: Some(v.clone()), ..Default::default() })
                        .collect(),
                ),
                ..Default::default()
            },
        })
        .collect()
}

#[skip_serializing_none]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct V2PhoneContact {
    pub ddi: Option<i64>,
    pub ddd: Option<i64>,
    pub number: Option<i64>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct V2Contact {
    pub email: Option<String>,
    pub phone: Option<V2PhoneContact>,
    pub cellphone: Option<V2PhoneContact>,
}

/// `Dados de endereço do agente`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2AgentAddress {
    pub street_type: Option<String>,
    pub street: Option<String>,
    pub street_number: Option<i64>,
    pub street_complement: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub zip_code: Option<i64>,
    /// `"lat,lng"` (ex.: `"-30.0440695,-51.1739015"`).
    pub geo_coordinate: Option<String>,
}

/// `Dados de endereço do local`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2LocalAddress {
    pub street_type: Option<String>,
    pub street: Option<String>,
    pub street_number: Option<i64>,
    /// Número alfanumérico.
    pub address_number: Option<String>,
    pub street_complement: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub zip_code: Option<String>,
    /// `"lat,lng"`.
    pub geo_coordinate: Option<String>,
    /// `true` geocodifica de forma síncrona; `false`, assíncrona.
    pub process_geocoordinate: Option<bool>,
}

/// `ServiceLocalRelationDTO` — corpo opcional do vínculo roteiro/programação × local (horas `HH:mm`).
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ServiceLocalRelation {
    pub treatment_order: Option<i64>,
    pub initial_hour: Option<String>,
    pub final_hour: Option<String>,
}

/// Entidades que aceitam custom fields e tags na v2 (`/customField/entity/{entity}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2CustomFieldEntity {
    Agent,
    CustomEntity,
    Item,
    LocalActivity,
    LocalItem,
    ServiceLocal,
    Task,
    TaskItem,
}

impl V2CustomFieldEntity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "AGENT",
            Self::CustomEntity => "CUSTOM_ENTITY",
            Self::Item => "ITEM",
            Self::LocalActivity => "LOCAL_ACTIVITY",
            Self::LocalItem => "LOCAL_ITEM",
            Self::ServiceLocal => "SERVICE_LOCAL",
            Self::Task => "TASK",
            Self::TaskItem => "TASK_ITEM",
        }
    }
}

/// Arquivo para `media().upload` — vira multipart/form-data (`file`, `description`, `type`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct V2MediaUpload {
    pub file: Vec<u8>,
    /// Nome enviado no multipart (padrão `blob`, como no SDK TS).
    pub filename: Option<String>,
    pub description: Option<String>,
    /// Campo `type` do multipart.
    pub media_type: Option<String>,
}

/// Corpo livre (para rotas cujo corpo a spec não documenta).
pub type V2Document = BTreeMap<String, serde_json::Value>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v1::types::CustomFieldValues;

    #[test]
    fn converte_custom_fields_do_estilo_v1() {
        let fields = custom_fields_from_map(&CustomFieldValues::new().with("regiao", "sul").with("tags", ["a", "b"]));
        assert_eq!(
            serde_json::to_value(fields).unwrap(),
            serde_json::json!([
                { "alternativeIdentifier": "regiao", "value": "sul" },
                { "alternativeIdentifier": "tags", "values": [{ "internalValue": "a" }, { "internalValue": "b" }] }
            ])
        );
    }

    #[test]
    fn entidade_serializa_em_maiusculas() {
        assert_eq!(serde_json::to_string(&V2CustomFieldEntity::LocalItem).unwrap(), "\"LOCAL_ITEM\"");
        assert_eq!(V2CustomFieldEntity::LocalItem.as_str(), "LOCAL_ITEM");
    }
}
