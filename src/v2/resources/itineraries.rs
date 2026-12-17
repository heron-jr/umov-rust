//! Roteiros (itinerários) e seus vínculos.

use std::sync::Arc;

use jiff::civil::Date;
use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::v2::link::{BodyLink, Link};
use crate::v2::transport::TransportV2;
use crate::v2::types::{V2Ref, V2Result, V2ServiceLocalRelation};
use crate::{EntityRef, Result};

// ---------- DTOs ----------

/// `ActivityRelationDTO` — atividade por `activity` (ref) ou `activity_id`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ItineraryActivityRelation {
    pub activity: Option<V2Ref>,
    pub activity_id: Option<i64>,
}

/// `AgentRelationDTO` — agente por `agent` (ref) ou `agent_id`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ItineraryAgentRelation {
    pub agent: Option<V2Ref>,
    pub agent_id: Option<i64>,
}

/// `TeamRelationDTO` — equipe por `team` (ref) ou `team_id`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ItineraryTeamRelation {
    pub team: Option<V2Ref>,
    pub team_id: Option<i64>,
}

/// `Contrato referente à entidade Itinerary (Roteiro) no umov.me` — POST /itinerary, PUT|PATCH /itinerary/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Itinerary {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    /// '1' sim · '0' não.
    pub active: Option<String>,
    /// `yyyy-MM-dd`.
    pub initial_date: Option<Date>,
    pub final_date: Option<Date>,
    /// '0' rota normal · '1' agendamento de tarefas · '2' ciclo de trabalho (default '0').
    pub schedule_type: Option<String>,
    /// '0' alguns · '1' todos · '2' equipes.
    pub agent_relationship: Option<String>,
    pub agents: Option<Vec<V2ItineraryAgentRelation>>,
    pub teams: Option<Vec<V2ItineraryTeamRelation>>,
    pub activities: Option<Vec<V2ItineraryActivityRelation>>,
    /// Locais de atendimento (nome `locais` como na spec).
    pub locais: Option<Vec<V2ServiceLocalRelation>>,
    pub task_type: Option<V2Ref>,
    pub task_type_id: Option<i64>,
    pub activity_origin: Option<String>,
    pub activity_origin_list: Option<Vec<String>>,
    /// '1' sim · '0' não.
    pub create_schedule_service_local: Option<String>,
    pub display_order: Option<i64>,
    /// 'N' sem exclusividade.
    pub exclusive: Option<String>,
    pub recurrence_repeat_mode: Option<String>,
    /// '1' sim · '0' não.
    pub repeated_locations: Option<String>,
    /// 'A' todos · 'S' alguns.
    pub research_relationship: Option<String>,
    pub task_schedule: Option<String>,
    pub team_execution: Option<String>,
    /// 'N' não.
    pub validate_task_in_field: Option<String>,
    /// Dias da semana: '1' sim · '0' não.
    pub monday: Option<String>,
    pub tuesday: Option<String>,
    pub wednesday: Option<String>,
    pub thursday: Option<String>,
    pub friday: Option<String>,
    pub saturday: Option<String>,
    pub sunday: Option<String>,
}

/// `DuplicateItinerary` — POST /itinerary/duplicate. `description` obrigatório; origem por
/// `source_id` OU `source_alternative_identifier`.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2DuplicateItinerary {
    pub description: String,
    pub alternative_identifier: Option<String>,
    pub source_id: Option<i64>,
    pub source_alternative_identifier: Option<String>,
}

impl V2DuplicateItinerary {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            alternative_identifier: None,
            source_id: None,
            source_alternative_identifier: None,
        }
    }
}

// ---------- Recursos ----------

/// `/itinerary`
#[derive(Debug, Clone)]
pub struct Itineraries(Endpoint);

impl Itineraries {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "itinerary"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Itinerary) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Itinerary) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Itinerary) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }

    /// POST `/itinerary/duplicate`
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn duplicate(&self, body: &V2DuplicateItinerary) -> Result<V2Result> {
        self.0.t.post("itinerary/duplicate", body).await
    }

    /// `/itinerary/{ref}/activity/{ref}` — refs do mesmo tipo (id/id ou altId/altId).
    pub fn activities(&self) -> Link {
        Link::new(&self.0.t, "itinerary", "activity")
    }

    /// `/itinerary/{ref}/agent/{ref}` — refs do mesmo tipo.
    pub fn agents(&self) -> Link {
        Link::new(&self.0.t, "itinerary", "agent")
    }

    /// `/itinerary/{ref}/team/{ref}` — refs do mesmo tipo.
    pub fn teams(&self) -> Link {
        Link::new(&self.0.t, "itinerary", "team")
    }

    /// `/itinerary/{ref}/service-local/{ref}` — corpo opcional (ordem e janela de horário).
    pub fn service_locals(&self) -> BodyLink<V2ServiceLocalRelation> {
        BodyLink::new(&self.0.t, "itinerary", "service-local")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roteiro_serializa_datas_e_locais() {
        let body = V2Itinerary {
            initial_date: Some(jiff::civil::date(2026, 11, 1)),
            schedule_type: Some("1".into()),
            locais: Some(vec![V2ServiceLocalRelation { treatment_order: Some(1), ..Default::default() }]),
            agents: Some(vec![V2ItineraryAgentRelation { agent_id: Some(9), ..Default::default() }]),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({
                "initialDate": "2026-11-01",
                "scheduleType": "1",
                "agents": [{ "agentId": 9 }],
                "locais": [{ "treatmentOrder": 1 }]
            })
        );
    }

    #[test]
    fn duplicar_exige_descricao() {
        let body = V2DuplicateItinerary {
            source_alternative_identifier: Some("R1".into()),
            ..V2DuplicateItinerary::new("Cópia")
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({ "description": "Cópia", "sourceAlternativeIdentifier": "R1" })
        );
    }
}
