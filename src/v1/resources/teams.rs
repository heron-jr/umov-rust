//! Membros de equipe (v1).

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Teams;
use crate::v1::envelope::parse_detail_response;
use crate::v1::types::Team;
use crate::v1::xml::serialize_entity;
use crate::{IdRef, Result};

/// `<agentTeam><agent><id/></agent><responsible/></agentTeam>` — validado contra a API real.
#[skip_serializing_none]
#[derive(Serialize)]
struct AgentTeamBody {
    agent: IdRef,
    responsible: Option<bool>,
}

// Os sub-paths de membro só aceitam o id INTERNO da equipe (a forma alternativeIdentifier/
// devolve 404 — validado). Por isso estes métodos recebem `i64`, não `EntityRef`:
// resolva o altId antes com `teams().get("ALT").await?.id`.
impl Teams {
    /// Adiciona um agente à equipe sem afetar os demais membros.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn add_member(&self, team_id: i64, agent_id: i64, responsible: Option<bool>) -> Result<()> {
        let xml = serialize_entity("agentTeam", &AgentTeamBody { agent: IdRef { id: agent_id }, responsible })?;
        self.transport.post(&format!("team/{team_id}/agent.xml"), &xml).await?;
        Ok(())
    }

    /// A equipe com o bloco `agentRelationship` do membro (a API responde com raiz `<team>`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn get_member(&self, team_id: i64, agent_id: i64) -> Result<Team> {
        let xml = self.transport.get(&format!("team/{team_id}/agent/{agent_id}.xml"), &Vec::new()).await?;
        parse_detail_response(&xml, "team")
    }

    /// Remove só o vínculo — o cadastro do agente permanece.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn remove_member(&self, team_id: i64, agent_id: i64) -> Result<()> {
        self.transport.delete(&format!("team/{team_id}/agent/{agent_id}.xml")).await?;
        Ok(())
    }
}
