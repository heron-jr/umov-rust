//! Históricos de execução (activityHistory).

use serde::Serialize;
use serde_json::{Map, Value};

use super::ActivityHistories;
use crate::v1::envelope::{parse_detail_response, parse_write_response};
use crate::v1::resource::Document;
use crate::v1::types::{ActivityHistory, ApprovalStatus, ExportStatusUpdate};
use crate::v1::xml::serialize_entity;
use crate::{EntityRef, Error, RelationRef, Result};

/// Criação de histórico via API: a atividade + campos livres.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ActivityHistoryCreate {
    pub activity: RelationRef,
    #[serde(flatten)]
    pub fields: Map<String, Value>,
}

impl ActivityHistoryCreate {
    pub fn new(activity: impl Into<RelationRef>) -> Self {
        Self { activity: activity.into(), fields: Map::new() }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApprovalBody {
    status_approval: ApprovalStatus,
}

impl ActivityHistories {
    /// Árvore completa activity › sections › items › fields › geo — a base para gerar laudos.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn hierarchical(&self, id: i64) -> Result<ActivityHistory> {
        let xml = self.transport.get(&format!("activityHistoryHierarchical/{id}.xml"), &Vec::new()).await?;
        parse_detail_response(&xml, "activityHistory")
    }

    /// Um item do histórico (`activityHistoryItem`): seção, item, campo e o valor coletado.
    /// A doc não detalha o formato — devolve a árvore do elemento `<activityHistoryItem>`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn item(&self, id: i64) -> Result<Document> {
        let xml = self.transport.get(&format!("activityHistoryItem/{id}.xml"), &Vec::new()).await?;
        parse_detail_response(&xml, "activityHistoryItem")
    }

    /// Cria um histórico para a tarefa (ela precisa estar pendente de envio ou em campo;
    /// pula as validações do mobile).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn create_for_schedule(
        &self,
        schedule: impl Into<EntityRef>,
        payload: &ActivityHistoryCreate,
    ) -> Result<i64> {
        let xml = serialize_entity("activityHistory", payload)?;
        let path = format!("schedule/{}/activityHistory.xml", schedule.into().v1_path());
        parse_write_response(&self.transport.post(&path, &xml).await?)?
            .id
            .ok_or_else(|| Error::UnexpectedResponse("create de activityHistory respondeu sem <resourceId>".into()))
    }

    /// Aprova ou rejeita. Só funciona enquanto o histórico está pendente de aprovação.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn set_approval(&self, id: i64, status: ApprovalStatus) -> Result<()> {
        self.post_update(&EntityRef::Id(id), &ApprovalBody { status_approval: status }).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn set_export_status(&self, id: i64, update: &ExportStatusUpdate) -> Result<()> {
        self.post_update(&EntityRef::Id(id), update).await
    }
}
