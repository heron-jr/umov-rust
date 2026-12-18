//! Tipos de domínio da API v1.
//!
//! Três famílias por entidade:
//! - **Detalhe** (`Agent`, `Schedule`…): o que `get` devolve. Campos não modelados ficam em
//!   `extra` (inclusive `customFields`), então nada que a API mande se perde.
//! - **Criação** (`AgentCreate`…): campos obrigatórios via `new(...)`; os opcionais com
//!   `..AgentCreate::new(...)` (sintaxe de "struct update").
//! - **Atualização** (`AgentUpdate`…): tudo opcional, `Default`; só os `Some` são enviados.
//!
//! Filtros (`AgentFilters`…) também são `Default`. O mapa `raw` passa qualquer parâmetro extra
//! (ex.: filtrar pelo valor de um custom field, cujo nome é específico do seu ambiente).
//!
//! Sobre os atributos que você vai ver aqui:
//! - `#[derive(Serialize)]`/`#[derive(Deserialize)]` geram a conversão de/para o formato da API;
//! - `#[serde(rename_all = "camelCase")]` faz `agent_type` virar `agentType`;
//! - `#[skip_serializing_none]` não envia campos `None` (essencial em updates parciais).

use std::collections::BTreeMap;

use jiff::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_with::skip_serializing_none;

use crate::Secret;
use crate::util::datetime::serialize_opt_date_time;
use crate::util::lenient;
pub use crate::{AltIdRef, IdRef, RelationRef};

/// Campos não modelados de um detalhe.
pub type Extra = serde_json::Map<String, Value>;

/// Parâmetros de query livres, achatados junto com os filtros tipados.
pub type RawQuery = BTreeMap<String, String>;

// ---------------------------------------------------------------------------------------------
// Custom fields
// ---------------------------------------------------------------------------------------------

/// Valor de um custom field: simples ou multivalorado (enviado como `a|b|c`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum CustomFieldValue {
    Single(String),
    Multi(Vec<String>),
}

impl From<&str> for CustomFieldValue {
    fn from(v: &str) -> Self {
        Self::Single(v.to_owned())
    }
}

impl From<String> for CustomFieldValue {
    fn from(v: String) -> Self {
        Self::Single(v)
    }
}

impl<S: Into<String>> From<Vec<S>> for CustomFieldValue {
    fn from(v: Vec<S>) -> Self {
        Self::Multi(v.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<String>, const N: usize> From<[S; N]> for CustomFieldValue {
    fn from(v: [S; N]) -> Self {
        Self::Multi(v.into_iter().map(Into::into).collect())
    }
}

/// Valores de custom fields: chave = alternativeIdentifier (ou nome) do campo.
///
/// ATENÇÃO: em campos multivalorados a API SUBSTITUI todos os valores existentes.
///
/// ```
/// use umov::v1::types::CustomFieldValues;
/// let cf = CustomFieldValues::new().with("regiao", "sul").with("tags", ["a", "b"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CustomFieldValues(BTreeMap<String, CustomFieldValue>);

impl CustomFieldValues {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adiciona um valor e devolve o próprio mapa (para encadear).
    pub fn with(mut self, field: impl Into<String>, value: impl Into<CustomFieldValue>) -> Self {
        self.insert(field, value);
        self
    }

    pub fn insert(&mut self, field: impl Into<String>, value: impl Into<CustomFieldValue>) {
        self.0.insert(field.into(), value.into());
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &CustomFieldValue)> {
        self.0.iter()
    }
}

impl<K: Into<String>, V: Into<CustomFieldValue>> FromIterator<(K, V)> for CustomFieldValues {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        Self(iter.into_iter().map(|(k, v)| (k.into(), v.into())).collect())
    }
}

/// Imagem importada por URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageImport {
    pub image_url_import: String,
}

// ---------------------------------------------------------------------------------------------
// Detalhe genérico de entidade relacionada (agentType, serviceLocal, situation…)
// ---------------------------------------------------------------------------------------------

/// Entidade aninhada num detalhe (ex.: o `agentType` de um agente).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Related {
    #[serde(default, deserialize_with = "lenient::opt_i64")]
    pub id: Option<i64>,
    pub description: Option<String>,
    pub name: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

// ---------------------------------------------------------------------------------------------
// Cadastros simples (agentType, teamType, group, itemCategory, serviceLocalType…)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimpleEntity {
    pub id: i64,
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimpleEntityCreate {
    pub description: String,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
}

impl SimpleEntityCreate {
    pub fn new(description: impl Into<String>) -> Self {
        Self { description: description.into(), alternative_identifier: None, active: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimpleEntityUpdate {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimpleEntityFilters {
    pub description: Option<String>,
    pub active: Option<bool>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// Agent
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    pub id: i64,
    #[serde(default)]
    pub name: String,
    pub login: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub alternative_identifier: Option<String>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub agent_type: Option<Related>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCreate {
    pub name: String,
    pub login: String,
    pub password: Secret,
    pub agent_type: RelationRef,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub custom_fields: Option<CustomFieldValues>,
    pub image: Option<ImageImport>,
}

impl AgentCreate {
    pub fn new(
        name: impl Into<String>,
        login: impl Into<String>,
        password: impl Into<Secret>,
        agent_type: impl Into<RelationRef>,
    ) -> Self {
        Self {
            name: name.into(),
            login: login.into(),
            password: password.into(),
            agent_type: agent_type.into(),
            alternative_identifier: None,
            active: None,
            email: None,
            observation: None,
            custom_fields: None,
            image: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentUpdate {
    pub name: Option<String>,
    pub login: Option<String>,
    pub password: Option<Secret>,
    pub agent_type: Option<RelationRef>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub custom_fields: Option<CustomFieldValues>,
    pub image: Option<ImageImport>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentFilters {
    pub name: Option<String>,
    pub active: Option<bool>,
    #[serde(rename = "agentType.description")]
    pub agent_type_description: Option<String>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_insert_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_insert_date_time: Option<DateTime>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// ServiceLocal
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceLocal {
    pub id: i64,
    pub description: Option<String>,
    pub corporate_name: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub city_neighborhood: Option<String>,
    pub street_type: Option<String>,
    pub street: Option<String>,
    pub street_number: Option<String>,
    pub street_complement: Option<String>,
    pub zip_code: Option<String>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub geo_coordinate: Option<String>,
    pub service_local_type: Option<Related>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceLocalCreate {
    pub description: String,
    pub corporate_name: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub city_neighborhood: Option<String>,
    pub street_type: Option<String>,
    pub street: Option<String>,
    pub street_number: Option<String>,
    pub street_complement: Option<String>,
    pub zip_code: Option<String>,
    pub email: Option<String>,
    pub observation: Option<String>,
    /// Se omitida, a uMov.me deriva do endereço (fica vazia se o endereço for inválido).
    pub geo_coordinate: Option<String>,
    pub service_local_type: Option<RelationRef>,
    pub custom_fields: Option<CustomFieldValues>,
}

impl ServiceLocalCreate {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            corporate_name: None,
            alternative_identifier: None,
            active: None,
            country: None,
            state: None,
            city: None,
            city_neighborhood: None,
            street_type: None,
            street: None,
            street_number: None,
            street_complement: None,
            zip_code: None,
            email: None,
            observation: None,
            geo_coordinate: None,
            service_local_type: None,
            custom_fields: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceLocalUpdate {
    pub description: Option<String>,
    pub corporate_name: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
    pub city_neighborhood: Option<String>,
    pub street_type: Option<String>,
    pub street: Option<String>,
    pub street_number: Option<String>,
    pub street_complement: Option<String>,
    pub zip_code: Option<String>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub geo_coordinate: Option<String>,
    pub service_local_type: Option<RelationRef>,
    pub custom_fields: Option<CustomFieldValues>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceLocalFilters {
    pub country: Option<String>,
    pub active: Option<bool>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_insert_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_insert_date_time: Option<DateTime>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// Schedule (tarefa)
// ---------------------------------------------------------------------------------------------

/// Situações documentadas de uma tarefa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleSituation {
    /// 30
    PendingSend,
    /// 40
    InField,
    /// 50
    Executed,
    /// 70
    Cancelled,
}

impl ScheduleSituation {
    pub fn code(self) -> i64 {
        match self {
            Self::PendingSend => 30,
            Self::InField => 40,
            Self::Executed => 50,
            Self::Cancelled => 70,
        }
    }
}

// A API espera o código numérico (`<id>70</id>`), não o nome da variante.
impl Serialize for ScheduleSituation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i64(self.code())
    }
}

/// `{ "id": <situação> }`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SituationRef {
    pub id: ScheduleSituation,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub id: i64,
    pub date: Option<String>,
    pub hour: Option<String>,
    pub observation: Option<String>,
    pub alternative_identifier: Option<String>,
    pub situation: Option<Related>,
    pub agent: Option<Related>,
    pub service_local: Option<Related>,
    pub schedule_type: Option<Related>,
    pub activities_origin: Option<String>,
    /// Atividades vinculadas — só na resposta de detalhe.
    pub activity_relationship: Option<Value>,
    pub custom_fields: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// `{ "activity": [...] }` — atividades de uma tarefa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActivityRelationship {
    pub activity: Vec<RelationRef>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleCreate {
    pub agent: RelationRef,
    pub service_local: RelationRef,
    pub date: Date,
    /// `HH:MM`
    pub hour: String,
    pub observation: Option<String>,
    pub alternative_identifier: Option<String>,
    pub schedule_type: Option<RelationRef>,
    pub activities_origin: Option<i64>,
    pub activity_relationship: Option<ActivityRelationship>,
    pub custom_fields: Option<CustomFieldValues>,
}

impl ScheduleCreate {
    pub fn new(
        agent: impl Into<RelationRef>,
        service_local: impl Into<RelationRef>,
        date: Date,
        hour: impl Into<String>,
    ) -> Self {
        Self {
            agent: agent.into(),
            service_local: service_local.into(),
            date,
            hour: hour.into(),
            observation: None,
            alternative_identifier: None,
            schedule_type: None,
            activities_origin: None,
            activity_relationship: None,
            custom_fields: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleUpdate {
    pub agent: Option<RelationRef>,
    pub service_local: Option<RelationRef>,
    pub date: Option<Date>,
    pub hour: Option<String>,
    pub observation: Option<String>,
    pub alternative_identifier: Option<String>,
    pub schedule_type: Option<RelationRef>,
    pub activities_origin: Option<i64>,
    pub activity_relationship: Option<ActivityRelationship>,
    pub custom_fields: Option<CustomFieldValues>,
    pub situation: Option<SituationRef>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleFilters {
    pub service_local: Option<i64>,
    #[serde(rename = "serviceLocal.alternativeIdentifier")]
    pub service_local_alternative_identifier: Option<String>,
    pub agent: Option<i64>,
    #[serde(rename = "agent.active")]
    pub agent_active: Option<bool>,
    /// 30 pendente de envio · 40 em campo · 50 executada · 70 cancelada.
    pub situation: Option<i64>,
    #[serde(rename = "situation.description")]
    pub situation_description: Option<String>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_insert_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_insert_date_time: Option<DateTime>,
    #[serde(rename = "scheduleType.alternativeIdentifier")]
    pub schedule_type_alternative_identifier: Option<String>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_execution_date: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_execution_date: Option<DateTime>,
    pub active: Option<bool>,
    pub alternative_identifier: Option<String>,
    /// Também serve para filtrar pelo valor de um custom field.
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// Activity / Section / SectionField (somente leitura na v1)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub id: i64,
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityFilters {
    pub description: Option<String>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_insert_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_insert_date_time: Option<DateTime>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub id: i64,
    pub description: Option<String>,
    pub order: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub mandatory: Option<bool>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SectionFilters {
    #[serde(rename = "activity.description")]
    pub activity_description: Option<String>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionField {
    pub id: i64,
    pub description: Option<String>,
    /// Código de letra do tipo do campo (ex.: I, L) — mapa não documentado pela uMov.me.
    #[serde(rename = "type")]
    pub field_type: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub alternative_identifier: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SectionFieldFilters {
    pub description: Option<String>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// ActivityHistory (execução)
// ---------------------------------------------------------------------------------------------

/// Histórico de execução. Em `hierarchical`, a árvore completa
/// (activity › sections › items › fields › geo) chega dentro de `activity.extra` e `extra`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityHistory {
    pub id: i64,
    pub status: Option<String>,
    pub start_time_on_system: Option<String>,
    pub finish_time_on_system: Option<String>,
    pub end_time_sync: Option<String>,
    pub execution_export_status: Option<String>,
    pub export_file_name: Option<String>,
    pub status_approval: Option<String>,
    pub activity: Option<Related>,
    pub schedule: Option<Related>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityHistoryFilters {
    pub schedule: Option<i64>,
    #[serde(rename = "schedule.alternativeIdentifier")]
    pub schedule_alternative_identifier: Option<String>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_start_time_on_system: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub end_start_time_on_system: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_finish_time_on_system: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub end_finish_time_on_system: Option<DateTime>,
    #[serde(rename = "activity.captureGPS")]
    pub activity_capture_gps: Option<bool>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

/// Status de aprovação aceito por `set_approval`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    /// 3
    Approved,
    /// 4
    Rejected,
}

impl Serialize for ApprovalStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i64(match self {
            Self::Approved => 3,
            Self::Rejected => 4,
        })
    }
}

/// Atualização do status de exportação de um histórico.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatusUpdate {
    pub execution_export_status: String,
    pub export_file_name: Option<String>,
}

// ---------------------------------------------------------------------------------------------
// GeoCoordinate (somente leitura)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeoCoordinate {
    pub id: i64,
    pub latitude: Option<String>,
    pub longitude: Option<String>,
    pub date: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub agent: Option<Related>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeoCoordinateFilters {
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub date: Option<DateTime>,
    pub agent: Option<i64>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_date: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_date: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_date_time: Option<DateTime>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// CustomField (valor individual de uma entidade)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldEntry {
    #[serde(default, deserialize_with = "lenient::opt_i64")]
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub description: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub value: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CustomFieldFilters {
    pub description: Option<String>,
    pub active: Option<bool>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// SubGroup / Item / AditionalInfoItem / SectionItem
// ---------------------------------------------------------------------------------------------

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubGroupCreate {
    pub description: String,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub group: Option<RelationRef>,
}

impl SubGroupCreate {
    pub fn new(description: impl Into<String>) -> Self {
        Self { description: description.into(), alternative_identifier: None, active: None, group: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubGroupUpdate {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub group: Option<RelationRef>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCreate {
    pub description: String,
    pub sub_group: RelationRef,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub item_category: Option<RelationRef>,
    pub custom_fields: Option<CustomFieldValues>,
    pub image: Option<ImageImport>,
}

impl ItemCreate {
    pub fn new(description: impl Into<String>, sub_group: impl Into<RelationRef>) -> Self {
        Self {
            description: description.into(),
            sub_group: sub_group.into(),
            alternative_identifier: None,
            active: None,
            item_category: None,
            custom_fields: None,
            image: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemUpdate {
    pub description: Option<String>,
    pub sub_group: Option<RelationRef>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub item_category: Option<RelationRef>,
    pub custom_fields: Option<CustomFieldValues>,
    pub image: Option<ImageImport>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemFilters {
    pub description: Option<String>,
    pub active: Option<bool>,
    pub sub_group: Option<i64>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_insert_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_insert_date_time: Option<DateTime>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

/// Grafia `aditional` é da própria API.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdditionalInfoItemCreate {
    pub featured_info: String,
    pub active: Option<bool>,
    pub item: Option<RelationRef>,
    pub section: Option<RelationRef>,
    pub service_local: Option<RelationRef>,
}

impl AdditionalInfoItemCreate {
    pub fn new(featured_info: impl Into<String>) -> Self {
        Self { featured_info: featured_info.into(), active: None, item: None, section: None, service_local: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdditionalInfoItemUpdate {
    pub featured_info: Option<String>,
    pub active: Option<bool>,
    pub item: Option<RelationRef>,
    pub section: Option<RelationRef>,
    pub service_local: Option<RelationRef>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionItemCreate {
    pub section: RelationRef,
    pub item: RelationRef,
    pub active: Option<bool>,
    pub order: Option<i64>,
    pub mandatory: Option<bool>,
}

impl SectionItemCreate {
    pub fn new(section: impl Into<RelationRef>, item: impl Into<RelationRef>) -> Self {
        Self { section: section.into(), item: item.into(), active: None, order: None, mandatory: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionItemUpdate {
    pub section: Option<RelationRef>,
    pub item: Option<RelationRef>,
    pub active: Option<bool>,
    pub order: Option<i64>,
    pub mandatory: Option<bool>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SectionItemFilters {
    pub active: Option<bool>,
    pub section: Option<i64>,
    pub item: Option<i64>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// Team
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: i64,
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub team_type: Option<Related>,
    pub agent_relationship: Option<Value>,
    #[serde(flatten)]
    pub extra: Extra,
}

/// Membro de equipe num payload: `{ agent: { id }, responsible? }`.
#[skip_serializing_none]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AgentTeam {
    pub agent: IdRef,
    pub responsible: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRelationship {
    pub agent_team: Vec<AgentTeam>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamCreate {
    pub description: String,
    /// A API só resolve esta relação por id interno (altId devolve `nonExistingId`).
    pub team_type: IdRef,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    /// ATENÇÃO: em update este bloco SUBSTITUI todos os membros. Prefira `add_member`/`remove_member`.
    pub agent_relationship: Option<AgentRelationship>,
}

impl TeamCreate {
    pub fn new(description: impl Into<String>, team_type_id: i64) -> Self {
        Self {
            description: description.into(),
            team_type: IdRef { id: team_type_id },
            alternative_identifier: None,
            active: None,
            agent_relationship: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamUpdate {
    pub description: Option<String>,
    pub team_type: Option<IdRef>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    /// ATENÇÃO: SUBSTITUI todos os membros existentes.
    pub agent_relationship: Option<AgentRelationship>,
}

// ---------------------------------------------------------------------------------------------
// Itinerary (rota)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Itinerary {
    pub id: i64,
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    #[serde(default, deserialize_with = "lenient::opt_i64")]
    pub origin: Option<i64>,
    #[serde(default, deserialize_with = "lenient::opt_i64")]
    pub agent_relation: Option<i64>,
    #[serde(default, deserialize_with = "lenient::opt_i64")]
    pub display_order: Option<i64>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub exclusive: Option<bool>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub itinerary_default: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItineraryCreate {
    pub description: String,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub origin: Option<i64>,
    pub agent_relation: Option<i64>,
    pub display_order: Option<i64>,
    pub exclusive: Option<bool>,
    pub itinerary_default: Option<bool>,
}

impl ItineraryCreate {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            alternative_identifier: None,
            active: None,
            origin: None,
            agent_relation: None,
            display_order: None,
            exclusive: None,
            itinerary_default: None,
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItineraryUpdate {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub origin: Option<i64>,
    pub agent_relation: Option<i64>,
    pub display_order: Option<i64>,
    pub exclusive: Option<bool>,
    pub itinerary_default: Option<bool>,
}

// ---------------------------------------------------------------------------------------------
// Vínculos
// ---------------------------------------------------------------------------------------------

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LinkFilters {
    #[serde(flatten)]
    pub raw: RawQuery,
}

/// Agente × atividade — a API só aceita alternativeIdentifier dos dois lados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentActivityCreate {
    pub agent: AltIdRef,
    pub activity: AltIdRef,
}

impl AgentActivityCreate {
    pub fn new(agent_alt_id: impl Into<String>, activity_alt_id: impl Into<String>) -> Self {
        Self { agent: AltIdRef::from(agent_alt_id.into()), activity: AltIdRef::from(activity_alt_id.into()) }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleItemCreate {
    pub schedule: RelationRef,
    pub item: RelationRef,
    pub custom_fields: Option<CustomFieldValues>,
}

impl ScheduleItemCreate {
    pub fn new(schedule: impl Into<RelationRef>, item: impl Into<RelationRef>) -> Self {
        Self { schedule: schedule.into(), item: item.into(), custom_fields: None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionSubGroupCreate {
    pub sub_group: RelationRef,
    pub section: RelationRef,
}

impl SectionSubGroupCreate {
    pub fn new(sub_group: impl Into<RelationRef>, section: impl Into<RelationRef>) -> Self {
        Self { sub_group: sub_group.into(), section: section.into() }
    }
}

/// Atualização do vínculo subgrupo × seção (`POST sectionSubGroup/{subGrupo}/{secao}.xml`).
/// Só os `Some` são enviados.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionSubGroupUpdate {
    pub sub_group: Option<RelationRef>,
    pub section: Option<RelationRef>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Weekdays {
    pub monday: Option<bool>,
    pub tuesday: Option<bool>,
    pub wednesday: Option<bool>,
    pub thursday: Option<bool>,
    pub friday: Option<bool>,
    pub saturday: Option<bool>,
    pub sunday: Option<bool>,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceLocalActivityCreate {
    pub service_local: RelationRef,
    pub activity: RelationRef,
    pub weekdays: Option<Weekdays>,
    pub custom_fields: Option<CustomFieldValues>,
}

impl ServiceLocalActivityCreate {
    pub fn new(service_local: impl Into<RelationRef>, activity: impl Into<RelationRef>) -> Self {
        Self { service_local: service_local.into(), activity: activity.into(), weekdays: None, custom_fields: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItineraryActivityCreate {
    pub itinerary: RelationRef,
    pub activity: RelationRef,
    /// Grafia com um 'm' só é da própria API.
    pub comunication_type: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItineraryAgentCreate {
    pub itinerary: RelationRef,
    pub agent: RelationRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItineraryServiceLocalCreate {
    pub itinerary: RelationRef,
    pub service_local: RelationRef,
    /// Ordem no roteiro e na exibição do mobile — obrigatório na API.
    pub treatment_order: i64,
}

// ---------------------------------------------------------------------------------------------
// CustomEntity (cadastros customizáveis)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEntity {
    pub id: i64,
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    #[serde(default, deserialize_with = "lenient::opt_bool")]
    pub active: Option<bool>,
    pub structural_function: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEntityFilters {
    pub description: Option<String>,
    pub structural_function: Option<String>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEntityEntryCreate {
    pub description: String,
    pub custom_fields: CustomFieldValues,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
}

impl CustomEntityEntryCreate {
    pub fn new(description: impl Into<String>, custom_fields: CustomFieldValues) -> Self {
        Self { description: description.into(), custom_fields, alternative_identifier: None, active: None }
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEntityEntryUpdate {
    pub description: Option<String>,
    pub custom_fields: Option<CustomFieldValues>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
}

// ---------------------------------------------------------------------------------------------
// Auditoria
// ---------------------------------------------------------------------------------------------

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AuditingFilters {
    /// Id do activityHistory.
    pub history: Option<i64>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditingValueFilters {
    pub key_information: Option<String>,
    #[serde(flatten)]
    pub raw: RawQuery,
}

// ---------------------------------------------------------------------------------------------
// Roteirizador
// ---------------------------------------------------------------------------------------------

/// Meio de transporte do roteirizador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportMode {
    /// 0
    Car,
    /// 1
    Walking,
    /// 2
    Bicycle,
}

impl Serialize for TransportMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i64(match self {
            Self::Car => 0,
            Self::Walking => 1,
            Self::Bicycle => 2,
        })
    }
}

/// Ponto de partida do roteirizador: um agente ou uma coordenada `"lat,lng"`.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum RoutingOrigin {
    Agent {
        agent: RelationRef,
        #[serde(rename = "transportMode")]
        transport_mode: Option<TransportMode>,
    },
    GeoCoordinate {
        #[serde(rename = "geoCoordinate")]
        geo_coordinate: String,
        #[serde(rename = "transportMode")]
        transport_mode: Option<TransportMode>,
    },
}

/// Tarefa a roteirizar, com dependências opcionais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingSchedule {
    pub schedule: RelationRef,
    pub dependencies: Vec<RelationRef>,
}

impl From<RelationRef> for RoutingSchedule {
    fn from(schedule: RelationRef) -> Self {
        Self { schedule, dependencies: vec![] }
    }
}

/// Requisição do roteirizador (`POST scheduleRouting.xml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRoutingRequest {
    pub origin: RoutingOrigin,
    /// Até 50 tarefas, todas com GPS válido.
    pub schedules: Vec<RoutingSchedule>,
    /// Padrão `true` — se o roteirizador deve ordenar as tarefas.
    pub route: Option<bool>,
    /// Padrão `true` — atualiza prioridade/status ('Em Preparação' → 'Pendente de Envio').
    pub update_schedules: Option<bool>,
    pub start_time: Option<DateTime>,
    /// Padrão `false` — usa Google Maps para estimar tempo/distância.
    pub estimate: Option<bool>,
}

impl ScheduleRoutingRequest {
    pub fn new(origin: RoutingOrigin, schedules: Vec<RoutingSchedule>) -> Self {
        Self { origin, schedules, route: None, update_schedules: None, start_time: None, estimate: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v1::xml::serialize_entity;

    #[test]
    fn schedule_create_vira_o_xml_da_api() {
        let payload = ScheduleCreate {
            observation: Some("Trocar filtro".into()),
            custom_fields: Some(CustomFieldValues::new().with("regiao", "sul").with("tags", ["a", "b"])),
            ..ScheduleCreate::new("TEC-042", RelationRef::id(9), jiff::civil::date(2026, 8, 1), "09:00")
        };
        assert_eq!(
            serialize_entity("schedule", &payload).unwrap(),
            "<schedule><agent><alternativeIdentifier>TEC-042</alternativeIdentifier></agent>\
             <serviceLocal><id>9</id></serviceLocal><date>2026-08-01</date><hour>09:00</hour>\
             <observation>Trocar filtro</observation>\
             <customFields><regiao>sul</regiao><tags>a|b</tags></customFields></schedule>"
        );
    }

    #[test]
    fn cancelamento_envia_codigo_70() {
        let update =
            ScheduleUpdate { situation: Some(SituationRef { id: ScheduleSituation::Cancelled }), ..Default::default() };
        assert_eq!(
            serialize_entity("schedule", &update).unwrap(),
            "<schedule><situation><id>70</id></situation></schedule>"
        );
    }

    #[test]
    fn detalhe_tolera_formatos_e_guarda_o_resto_em_extra() {
        let agent: Agent = serde_json::from_value(serde_json::json!({
            "id": 7, "name": "Ana", "active": true,
            "agentType": { "id": 2, "description": "Técnico" },
            "customFields": { "regiao": "sul" }
        }))
        .unwrap();
        assert_eq!(agent.agent_type.unwrap().id, Some(2));
        assert_eq!(agent.extra["customFields"]["regiao"], "sul");

        let it: Itinerary = serde_json::from_value(
            serde_json::json!({ "id": 1, "displayOrder": "3", "exclusive": "false", "origin": "" }),
        )
        .unwrap();
        assert_eq!((it.display_order, it.exclusive, it.origin), (Some(3), Some(false), None));
    }
}
