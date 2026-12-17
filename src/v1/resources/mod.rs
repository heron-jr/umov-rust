//! Recursos da v1.
//!
//! A maioria é só um apelido (`type`) do [`Resource`] genérico com os tipos certos. Os que têm
//! operações extras ganham métodos em blocos `impl` próprios (ex.: [`Schedules::cancel`]).

mod activity_histories;
mod custom_entities;
mod custom_fields;
mod files;
mod links;
mod messaging;
mod mix;
mod schedules;
mod teams;

pub use activity_histories::ActivityHistoryCreate;
pub use custom_fields::CustomFieldOwner;
pub use files::{ImportFiles, ImportLayouts};
pub use links::{DeletableLink, ItineraryLink, LinkResource};
pub use messaging::{MessageSend, Messages, PushNotificationSend, PushNotifications, Sms, SmsSend, SmsTarget};
pub use mix::Mix;

use super::envelope::ListStub;
use super::resource::{BatchSpec, Document, NoWrite, Resource, upsert_batch};
use super::types::*;
use crate::Result;

/// Recurso somente leitura.
pub type ReadOnly<D, F> = Resource<D, NoWrite, NoWrite, F>;

// Pessoas
pub type Agents = Resource<Agent, AgentCreate, AgentUpdate, AgentFilters>;
/// Cadastros simples: agentType, teamType, group, itemCategory, serviceLocalType…
pub type SimpleResource = Resource<SimpleEntity, SimpleEntityCreate, SimpleEntityUpdate, SimpleEntityFilters>;
pub type Teams = Resource<Team, TeamCreate, TeamUpdate, SimpleEntityFilters>;

// Formulários (somente leitura por limitação da API)
pub type Activities = ReadOnly<Activity, ActivityFilters>;
pub type Sections = ReadOnly<Section, SectionFilters>;
pub type SectionFields = ReadOnly<SectionField, SectionFieldFilters>;
/// mathExpression, logicalExpression, exportLayout.
pub type ReadOnlySimple = ReadOnly<SimpleEntity, SimpleEntityFilters>;

// Itens
pub type Items = Resource<SimpleEntity, ItemCreate, ItemUpdate, ItemFilters>;
pub type SubGroups = Resource<SimpleEntity, SubGroupCreate, SubGroupUpdate, SimpleEntityFilters>;
pub type AdditionalInfoItems =
    Resource<SimpleEntity, AdditionalInfoItemCreate, AdditionalInfoItemUpdate, SimpleEntityFilters>;
pub type SectionItems = Resource<SimpleEntity, SectionItemCreate, SectionItemUpdate, SectionItemFilters>;

// Locais
pub type ServiceLocals = Resource<ServiceLocal, ServiceLocalCreate, ServiceLocalUpdate, ServiceLocalFilters>;

// Tarefas e execução
pub type Schedules = Resource<Schedule, ScheduleCreate, ScheduleUpdate, ScheduleFilters>;
pub type ActivityHistories = ReadOnly<ActivityHistory, ActivityHistoryFilters>;
pub type GeoCoordinates = ReadOnly<GeoCoordinate, GeoCoordinateFilters>;
/// Dados de auditoria do device (modelo, OS, IMEI, bateria…) — Android v04.54+.
pub type Auditing = ReadOnly<Document, AuditingFilters>;
pub type AuditingValues = ReadOnly<Document, AuditingValueFilters>;

// Rotas
pub type Itineraries = Resource<Itinerary, ItineraryCreate, ItineraryUpdate, SimpleEntityFilters>;

// Customizáveis
/// A estrutura dos cadastros customizáveis é somente leitura; as entries são editáveis.
pub type CustomEntities = ReadOnly<CustomEntity, CustomEntityFilters>;
pub type CustomEntityEntries =
    Resource<SimpleEntity, CustomEntityEntryCreate, CustomEntityEntryUpdate, SimpleEntityFilters>;
/// Custom fields de um registro específico (`umov.custom_fields(dono, ref)`).
pub type EntityCustomFields = ReadOnly<CustomFieldEntry, CustomFieldFilters>;

impl Items {
    /// Upsert em lote por alternativeIdentifier — ATÔMICO, máx. 100.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `items` tiver mais de 100 itens (use a variante `_chunked`).
    pub async fn upsert_batch(&self, items: &[ItemCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, ITEMS_BATCH, items, false).await
    }

    /// Divide em lotes de 100 enviados em sequência (cada lote atômico à parte).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn upsert_batch_chunked(&self, items: &[ItemCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, ITEMS_BATCH, items, true).await
    }
}

const ITEMS_BATCH: BatchSpec<'static> = BatchSpec { path: "items", wrapper: "items", item_root: "item", max: 100 };

impl ServiceLocals {
    /// Upsert em lote por alternativeIdentifier — ATÔMICO, máx. 100.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `items` tiver mais de 100 itens (use a variante `_chunked`).
    pub async fn upsert_batch(&self, items: &[ServiceLocalCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, LOCALS_BATCH, items, false).await
    }

    /// Divide em lotes de 100 enviados em sequência (cada lote atômico à parte).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn upsert_batch_chunked(&self, items: &[ServiceLocalCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, LOCALS_BATCH, items, true).await
    }
}

const LOCALS_BATCH: BatchSpec<'static> =
    BatchSpec { path: "serviceLocals", wrapper: "serviceLocals", item_root: "serviceLocal", max: 100 };

impl Auditing {
    /// Valores de auditoria (`auditingValue`).
    pub fn values(&self) -> AuditingValues {
        Resource::new(&self.transport, "auditingValue")
    }

    /// Auditoria hierárquica de um histórico. `values` filtra os campos (ex.: `["PlatformOS", "IMEI"]`).
    /// Shape não documentado — devolve a árvore parseada.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn hierarchical(&self, history_id: i64, values: &[&str]) -> Result<Document> {
        let query = if values.is_empty() { vec![] } else { vec![("values".to_owned(), values.join(","))] };
        let xml = self.transport.get(&format!("auditingHierarchical/{history_id}.xml"), &query).await?;
        super::envelope::parse_document(&xml)
    }
}
