//! Cliente da API 2.0.

use std::sync::Arc;

use super::resources::{activities, agents, custom, items, itineraries, locals, platform, tasks, teams};
use super::transport::TransportV2;
use crate::http::HttpOptions;
use crate::{Error, Result};

/// Cliente da API 2.0 (JSON): cobre todas as operações da API, que são de gravação
/// (a uMov.me não oferece consultas na 2.0).
///
/// Use avulso (`UmovV2Client::new(app_id, app_key)`) ou pelo cliente principal
/// (`UmovClient::builder().v2(app_id, app_key)` → `umov.v2()?`). Barato de clonar.
///
/// ```no_run
/// # async fn demo() -> umov::Result<()> {
/// use umov::v2::{UmovV2Client, V2AgentType};
///
/// let v2 = UmovV2Client::new(2, "app-key")?;
/// let criado = v2.agent_types().create(&V2AgentType {
///     description: Some("Técnico".into()),
///     alternative_identifier: Some("TEC".into()),
///     ..Default::default()
/// }).await?;
/// println!("id = {:?}", criado.id);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct UmovV2Client {
    t: Arc<TransportV2>,
}

impl UmovV2Client {
    /// `app_id` é o inteiro único do ambiente (aceita `2` ou `"2"`); `app_key` é o token da API 2.0.
    ///
    /// # Errors
    ///
    /// [`Error::Config`](crate::Error::Config) se `app_id` ou `app_key` estiverem vazios.
    pub fn new(app_id: impl ToString, app_key: impl Into<String>) -> Result<Self> {
        Self::with_options(app_id.to_string(), app_key.into(), None, &HttpOptions::default())
    }

    pub(crate) fn with_options(
        app_id: String,
        app_key: String,
        base_url: Option<String>,
        http: &HttpOptions,
    ) -> Result<Self> {
        if app_id.trim().is_empty() || app_key.trim().is_empty() {
            return Err(Error::Config("UmovV2Client: app_id e app_key são obrigatórios".into()));
        }
        Ok(Self { t: Arc::new(TransportV2::new(app_id, app_key, base_url, http)) })
    }

    /// Transporte JSON — para chamar rotas que ainda não têm wrapper no SDK.
    pub fn transport(&self) -> &TransportV2 {
        &self.t
    }

    // ---------- Pessoas ----------
    pub fn agents(&self) -> agents::Agents {
        agents::Agents::new(&self.t)
    }
    pub fn agent_types(&self) -> agents::AgentTypes {
        agents::AgentTypes::new(&self.t)
    }
    pub fn absences(&self) -> agents::Absences {
        agents::Absences::new(&self.t)
    }
    pub fn work_journeys(&self) -> agents::WorkJourneys {
        agents::WorkJourneys::new(&self.t)
    }
    pub fn work_day_journeys(&self) -> agents::WorkDayJourneys {
        agents::WorkDayJourneys::new(&self.t)
    }
    pub fn password_policies(&self) -> agents::PasswordPolicies {
        agents::PasswordPolicies::new(&self.t)
    }
    pub fn teams(&self) -> teams::Teams {
        teams::Teams::new(&self.t)
    }

    // ---------- Itens ----------
    pub fn items(&self) -> items::Items {
        items::Items::new(&self.t)
    }
    pub fn sub_groups(&self) -> items::SubGroups {
        items::SubGroups::new(&self.t)
    }
    pub fn additional_info_items(&self) -> items::AdditionalInfoItems {
        items::AdditionalInfoItems::new(&self.t)
    }

    // ---------- Locais ----------
    pub fn locals(&self) -> locals::Locals {
        locals::Locals::new(&self.t)
    }
    pub fn local_types(&self) -> locals::LocalTypes {
        locals::LocalTypes::new(&self.t)
    }
    pub fn local_groups(&self) -> locals::LocalGroups {
        locals::LocalGroups::new(&self.t)
    }
    pub fn local_classifications(&self) -> locals::LocalClassifications {
        locals::LocalClassifications::new(&self.t)
    }
    pub fn tags(&self) -> locals::Tags {
        locals::Tags::new(&self.t)
    }

    // ---------- Tarefas ----------
    pub fn tasks(&self) -> tasks::Tasks {
        tasks::Tasks::new(&self.t)
    }
    pub fn task_types(&self) -> tasks::TaskTypes {
        tasks::TaskTypes::new(&self.t)
    }
    pub fn task_schedules(&self) -> tasks::TaskSchedules {
        tasks::TaskSchedules::new(&self.t)
    }
    pub fn geocoordinates(&self) -> tasks::Geocoordinates {
        tasks::Geocoordinates::new(&self.t)
    }

    // ---------- Formulários (escrita — a v1 só lê) ----------
    pub fn activities(&self) -> activities::Activities {
        activities::Activities::new(&self.t)
    }
    pub fn activity_types(&self) -> activities::ActivityTypes {
        activities::ActivityTypes::new(&self.t)
    }
    pub fn formulas(&self) -> activities::Formulas {
        activities::Formulas::new(&self.t)
    }

    // ---------- Customizáveis ----------
    pub fn custom_entities(&self) -> custom::CustomEntities {
        custom::CustomEntities::new(&self.t)
    }
    pub fn custom_entity_entries(&self) -> custom::CustomEntityEntries {
        custom::CustomEntityEntries::new(&self.t)
    }
    pub fn custom_fields(&self) -> custom::CustomFields {
        custom::CustomFields::new(&self.t)
    }

    // ---------- Rotas ----------
    pub fn itineraries(&self) -> itineraries::Itineraries {
        itineraries::Itineraries::new(&self.t)
    }

    // ---------- Plataforma / admin ----------
    pub fn media(&self) -> platform::Media {
        platform::Media::new(&self.t)
    }
    pub fn system_parameters(&self) -> platform::SystemParameters {
        platform::SystemParameters::new(&self.t)
    }
    pub fn appearances(&self) -> platform::Appearances {
        platform::Appearances::new(&self.t)
    }
    pub fn feature_toggles(&self) -> platform::FeatureToggles {
        platform::FeatureToggles::new(&self.t)
    }
}
