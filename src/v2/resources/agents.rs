//! Pessoas: agentes, tipos de agente, ausências, jornadas e políticas de senha.

use std::sync::Arc;

use jiff::civil::DateTime;
use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::util::datetime::serialize_opt_date_time;
use crate::v2::link::Link;
use crate::v2::transport::TransportV2;
use crate::v2::types::{V2AgentAddress, V2CustomField, V2Image, V2PhoneContact, V2Ref, V2Result};
use crate::{EntityRef, Result, Secret};

// ---------- DTOs ----------

#[skip_serializing_none]
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2AgentCapacity {
    pub capacity1: Option<f64>,
    pub capacity2: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2AgentAccessType {
    All,
    OnlyOauth,
    OnlyPassword,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum V2Language {
    #[serde(rename = "en_US")]
    EnUs,
    #[serde(rename = "es_ES")]
    EsEs,
    #[serde(rename = "pt_BR")]
    PtBr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2LocationProvider {
    Google,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2LocationPrecision {
    LessPrecision,
    MorePrecision,
}

/// `Data object de dados do agente` — POST /agents, PUT|PATCH /agents/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Agent {
    pub name: Option<String>,
    pub login: Option<String>,
    /// Só na criação. Aparece como `***` no `Debug`.
    pub password: Option<Secret>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub email: Option<String>,
    pub observation: Option<String>,
    pub agent_type: Option<V2Ref>,
    /// Perfil de acesso — obrigatório se `web_user: true` (`field_required:accessRole`).
    pub access_role: Option<V2Ref>,
    pub idiom: Option<V2Ref>,
    pub weekly_workday: Option<V2Ref>,
    pub activities: Option<Vec<V2Ref>>,
    pub address: Option<V2AgentAddress>,
    pub phone: Option<V2PhoneContact>,
    pub cellphone: Option<V2PhoneContact>,
    pub image: Option<V2Image>,
    pub custom_fields: Option<Vec<V2CustomField>>,
    pub capacity: Option<V2AgentCapacity>,
    pub web_user: Option<bool>,
    pub mobile_user: Option<bool>,
    pub agent_access_type: Option<V2AgentAccessType>,
    pub available_to_work: Option<bool>,
    pub change_password: Option<bool>,
    pub memorize_password_on_mobile: Option<bool>,
    #[serde(rename = "lockLoginOnIMEIChange")]
    pub lock_login_on_imei_change: Option<bool>,
    pub ignore_team_filter: Option<bool>,
    pub should_change_alternative_identifier: Option<bool>,
    /// `"TRUE"`/`"FALSE"` na spec.
    pub task_execution_priority: Option<crate::v2::types::V2Bool>,
    pub language: Option<V2Language>,
    pub timezone: Option<String>,
    pub timezone_location: Option<String>,
    pub geo_location_timezone: Option<String>,
    /// '0' letras e números · '1' só letras · '2' só números.
    pub password_policy: Option<String>,
    /// '0' não valida · '1' responsável do local · '2' rota · '3' equipe responsável.
    pub validate_agent_portfolio: Option<String>,
    pub provider_general: Option<V2LocationProvider>,
    pub provider_general_precision: Option<V2LocationPrecision>,
    pub provider_tracking: Option<V2LocationProvider>,
    pub provider_tracking_precision: Option<V2LocationPrecision>,
    pub gps_distance_in_meters_capture: Option<f64>,
    pub gps_time_in_minutes_capture: Option<f64>,
    pub current_status_work_journey: Option<i64>,
}

/// `Contrato referente ao tipo de agente` — `description` obrigatório.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2AgentType {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
}

/// `Data object de dados da ausência do agente` — POST /absence.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Absence {
    pub alternative_identifier: Option<String>,
    /// '0' ignorar agenda · '1' transferir para `destination_agent` · '2' não permitir login.
    pub action: Option<String>,
    pub active: Option<bool>,
    pub description: Option<String>,
    pub origin_agent: Option<V2Ref>,
    /// Obrigatório quando `action` = '1' (`field_required:destinationAgent`).
    pub destination_agent: Option<V2Ref>,
    /// Enviado como `yyyy-MM-dd HH:mm:ss` — ISO com `T` é REJEITADO pela API (validado em 2026-10-29).
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub initial_date_time: Option<DateTime>,
    #[serde(serialize_with = "serialize_opt_date_time")]
    pub final_date_time: Option<DateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TaskCreationValidation {
    DontValidate,
    ValidateAndAskConfirmation,
    ValidateAndBlock,
}

/// `Data object de dados da jornada de trabalho` — /workJourney e /workDayJourney.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2WorkJourney {
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub description: Option<String>,
    pub active: Option<bool>,
    /// ATENÇÃO: qualquer valor devolveu `Data integrity violation` na API real (2026-10-29);
    /// omita até a uMov.me corrigir.
    pub task_creation_validation: Option<V2TaskCreationValidation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl V2Weekday {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Monday => "MONDAY",
            Self::Tuesday => "TUESDAY",
            Self::Wednesday => "WEDNESDAY",
            Self::Thursday => "THURSDAY",
            Self::Friday => "FRIDAY",
            Self::Saturday => "SATURDAY",
            Self::Sunday => "SUNDAY",
        }
    }
}

/// `PasswordPolicyRequest` — todos obrigatórios.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2PasswordPolicy {
    pub minimum_characters: i64,
    pub minimum_lower_characters: i64,
    pub minimum_upper_characters: i64,
    pub minimum_numeric_characters: i64,
    pub minimum_special_characters: i64,
    pub passwords_to_keep: i64,
    pub prevent_password_reuse: bool,
}

// ---------- Recursos ----------

/// `/agents`
#[derive(Debug, Clone)]
pub struct Agents(Endpoint);

impl Agents {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "agents"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Agent) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Agent) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Agent) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// `/agents/{ref}/activity/{ref}` — refs do mesmo tipo (id/id ou altId/altId).
    pub fn activities(&self) -> Link {
        Link::new(&self.0.t, "agents", "activity")
    }
}

/// `/agentType`
#[derive(Debug, Clone)]
pub struct AgentTypes(Endpoint);

impl AgentTypes {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "agentType"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2AgentType) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2AgentType) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2AgentType) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }
}

/// `/absence`
#[derive(Debug, Clone)]
pub struct Absences(Endpoint);

impl Absences {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "absence"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Absence) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Absence) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Absence) -> Result<V2Result> {
        self.0.patch(r, body).await
    }
}

/// `/workJourney`
#[derive(Debug, Clone)]
pub struct WorkJourneys(Endpoint);

impl WorkJourneys {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "workJourney"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2WorkJourney) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2WorkJourney) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }

    /// Dias da jornada — a spec só expõe por altId da jornada.
    pub fn work_days(&self, journey_alt_id: impl Into<String>) -> WorkDays {
        let path = format!("workJourney/{}/work-days", EntityRef::alt(journey_alt_id).v2_path());
        WorkDays { t: Arc::clone(&self.0.t), path }
    }
}

/// `/workJourney/alt-id/{alt}/work-days`
#[derive(Debug, Clone)]
pub struct WorkDays {
    t: Arc<TransportV2>,
    path: String,
}

impl WorkDays {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2WorkJourney) -> Result<V2Result> {
        self.t.post(&self.path, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, body: &V2WorkJourney) -> Result<V2Result> {
        self.t.put(&self.path, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, day: V2Weekday) -> Result<V2Result> {
        self.t.delete(&format!("{}/{}", self.path, day.as_str())).await
    }
}

/// `/workDayJourney`
#[derive(Debug, Clone)]
pub struct WorkDayJourneys(Endpoint);

impl WorkDayJourneys {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "workDayJourney"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2WorkJourney) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// Só por id interno na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, id: i64, body: &V2WorkJourney) -> Result<V2Result> {
        self.0.t.patch(&self.0.at_id(id), body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, id: i64) -> Result<V2Result> {
        self.0.t.delete(&self.0.at_id(id)).await
    }
}

/// `/password-policies`
#[derive(Debug, Clone)]
pub struct PasswordPolicies(Endpoint);

impl PasswordPolicies {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "password-policies"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2PasswordPolicy) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, id: i64, body: &V2PasswordPolicy) -> Result<V2Result> {
        self.0.t.put(&self.0.at_id(id), body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, id: i64) -> Result<V2Result> {
        self.0.t.delete(&self.0.at_id(id)).await
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn ausencia_usa_data_hora_com_espaco() {
        let body =
            V2Absence { initial_date_time: Some(jiff::civil::date(2026, 11, 1).at(8, 0, 0, 0)), ..Default::default() };
        assert_eq!(serde_json::to_string(&body).unwrap(), r#"{"initialDateTime":"2026-11-01 08:00:00"}"#);
    }

    #[test]
    fn agente_usa_os_nomes_da_spec() {
        let body = V2Agent {
            lock_login_on_imei_change: Some(true),
            language: Some(V2Language::PtBr),
            agent_access_type: Some(V2AgentAccessType::OnlyOauth),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            serde_json::json!({ "lockLoginOnIMEIChange": true, "agentAccessType": "ONLY_OAUTH", "language": "pt_BR" })
        );
    }
}
