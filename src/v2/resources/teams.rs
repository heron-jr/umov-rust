//! Equipes e seus vínculos com agentes e locais.

use std::sync::Arc;

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::v2::link::Link;
use crate::v2::transport::{TransportV2, V2Method};
use crate::v2::types::{V2Ref, V2Result};
use crate::{EntityRef, Result};

// ---------- DTOs ----------

/// `Informações de relacionamento de um agente a equipe` — item de `agent_relationship` e corpo de
/// POST /team/alt-id/{alt}/agent.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TeamAgentRelationship {
    /// Identificador alternativo do agente.
    pub alternative_identifier: String,
    pub team_responsible: Option<bool>,
}

impl V2TeamAgentRelationship {
    pub fn new(agent_alt_id: impl Into<String>) -> Self {
        Self { alternative_identifier: agent_alt_id.into(), team_responsible: None }
    }
}

/// `Data object de dados da equipe` — POST /team, PATCH /team/{ref}. `description` obrigatório na criação.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Team {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    /// Vincula agentes pelo altId (a spec só documenta `alternativeIdentifier`).
    pub agent_relationship: Option<Vec<V2TeamAgentRelationship>>,
    /// Equipe responsável por esta equipe.
    pub team_responsible: Option<V2Ref>,
    pub team_type: Option<V2Ref>,
}

/// `TeamResponsibleDTO` — corpo do vínculo equipe × agente.
#[skip_serializing_none]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TeamResponsible {
    pub team_responsible: Option<bool>,
}

// ---------- Recursos ----------

/// `/team`
#[derive(Debug, Clone)]
pub struct Teams(Endpoint);

impl Teams {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "team"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Team) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Team) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// Vínculo equipe × agente — refs do mesmo tipo (id/id ou altId/altId).
    pub fn agents(&self) -> TeamAgents {
        TeamAgents { t: Arc::clone(&self.0.t) }
    }

    /// `/team/{ref}/local/{ref}` — refs do mesmo tipo.
    pub fn locals(&self) -> Link {
        Link::new(&self.0.t, "team", "local")
    }
}

/// Vínculo equipe × agente — refs do mesmo tipo (id/id ou altId/altId).
///
/// Por altId a API usa `/team/alt-id/{t}/agent/{a}` (agente SEM `alt-id/`) em POST/PUT/PATCH
/// e `/team/alt-id/{t}/agent/alt-id/{a}` no DELETE; por id é sempre `/team/{id}/agent/{id}`.
#[derive(Debug, Clone)]
pub struct TeamAgents {
    t: Arc<TransportV2>,
}

impl TeamAgents {
    /// POST — corpo opcional.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn add(
        &self,
        team: impl Into<EntityRef>,
        agent: impl Into<EntityRef>,
        body: Option<&V2TeamResponsible>,
    ) -> Result<V2Result> {
        let path = write_path(&team.into(), &agent.into())?;
        match body {
            Some(b) => self.t.post(&path, b).await,
            None => self.t.request_empty(V2Method::Post, &path).await,
        }
    }

    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn put(
        &self,
        team: impl Into<EntityRef>,
        agent: impl Into<EntityRef>,
        body: &V2TeamResponsible,
    ) -> Result<V2Result> {
        self.t.put(&write_path(&team.into(), &agent.into())?, body).await
    }

    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn patch(
        &self,
        team: impl Into<EntityRef>,
        agent: impl Into<EntityRef>,
        body: &V2TeamResponsible,
    ) -> Result<V2Result> {
        self.t.patch(&write_path(&team.into(), &agent.into())?, body).await
    }

    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn remove(&self, team: impl Into<EntityRef>, agent: impl Into<EntityRef>) -> Result<V2Result> {
        self.t.delete(&delete_path(&team.into(), &agent.into())?).await
    }

    /// POST `/team/alt-id/{teamAlt}/agent` — agente identificado no corpo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add_by_alt_id(
        &self,
        team_alt_id: impl Into<String>,
        body: &V2TeamAgentRelationship,
    ) -> Result<V2Result> {
        self.t.post(&format!("team/{}/agent", EntityRef::alt(team_alt_id).v2_path()), body).await
    }

    /// DELETE `/team/{ref}/agents` — desvincula todos os agentes.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove_all(&self, team: impl Into<EntityRef>) -> Result<V2Result> {
        self.t.delete(&format!("team/{}/agents", team.into().v2_path())).await
    }
}

/// POST/PUT/PATCH: por altId o agente vai sem o prefixo `alt-id/`.
fn write_path(team: &EntityRef, agent: &EntityRef) -> Result<String> {
    team.ensure_same_kind(agent, "team/agent")?;
    Ok(format!("team/{}/agent/{}", team.v2_path(), agent.encoded_value()))
}

/// DELETE: forma regular, com `alt-id/` dos dois lados.
fn delete_path(team: &EntityRef, agent: &EntityRef) -> Result<String> {
    team.ensure_same_kind(agent, "team/agent")?;
    Ok(format!("team/{}/agent/{}", team.v2_path(), agent.v2_path()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[test]
    fn escrita_por_alt_id_omite_prefixo_do_agente() {
        let path = write_path(&EntityRef::from("EQ 1"), &EntityRef::from("AG/1")).unwrap();
        assert_eq!(path, "team/alt-id/EQ%201/agent/AG%2F1");
    }

    #[test]
    fn delete_por_alt_id_usa_prefixo_dos_dois_lados() {
        let path = delete_path(&EntityRef::from("EQ"), &EntityRef::from("AG")).unwrap();
        assert_eq!(path, "team/alt-id/EQ/agent/alt-id/AG");
    }

    #[test]
    fn por_id_e_sempre_igual() {
        let (team, agent) = (EntityRef::from(1), EntityRef::from(2));
        assert_eq!(write_path(&team, &agent).unwrap(), "team/1/agent/2");
        assert_eq!(delete_path(&team, &agent).unwrap(), "team/1/agent/2");
    }

    #[test]
    fn recusa_forma_mista() {
        assert!(matches!(write_path(&EntityRef::from(1), &EntityRef::from("AG")), Err(Error::InvalidInput(_))));
        assert!(matches!(delete_path(&EntityRef::from("EQ"), &EntityRef::from(2)), Err(Error::InvalidInput(_))));
    }

    #[test]
    fn equipe_serializa_relacionamentos() {
        let body = V2Team {
            description: Some("Equipe Sul".into()),
            agent_relationship: Some(vec![V2TeamAgentRelationship {
                team_responsible: Some(true),
                ..V2TeamAgentRelationship::new("AG1")
            }]),
            team_type: Some(V2Ref::alt("TIPO")),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({
                "description": "Equipe Sul",
                "agentRelationship": [{ "alternativeIdentifier": "AG1", "teamResponsible": true }],
                "teamType": { "alternativeIdentifier": "TIPO" }
            })
        );
    }
}
