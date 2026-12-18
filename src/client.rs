//! O cliente principal.

use std::sync::Arc;
use std::time::Duration;

use crate::http::HttpOptions;
use crate::v1::resources::*;
use crate::v1::token::{Credentials, get_token_with};
use crate::v1::transport::Transport;
use crate::v1::{PageSize, Resource};
use crate::{EntityRef, Error, Result, UmovV2Client};

/// Cliente da uMov.me. Barato de clonar: compartilha conexões e o rate limiter entre as cópias.
///
/// Cada método (`agents()`, `schedules()`…) devolve um recurso leve, criado na hora.
#[derive(Debug, Clone)]
pub struct UmovClient {
    v1: Arc<Transport>,
    v2: Option<UmovV2Client>,
    mix: Arc<Mix>,
}

impl UmovClient {
    /// Cliente só com a API v1 e as opções padrão.
    ///
    /// # Errors
    ///
    /// [`Error::Config`](crate::Error::Config) se `api_key` estiver vazia.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # fn exemplo() -> umov::Result<()> {
    /// let umov = umov::UmovClient::new(std::env::var("UMOV_API_KEY").unwrap_or_default())?;
    /// # let _ = umov;
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Configuração completa (v2, timeouts, rate limit, tamanho de página…).
    pub fn builder() -> UmovClientBuilder {
        UmovClientBuilder::default()
    }

    /// Autentica com login/senha/domínio via `POST /token.xml` e devolve um cliente pronto.
    ///
    /// ATENÇÃO: regenerar o token no Center invalida integrações que usam o token recuperado.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1. Login, senha ou domínio recusados viram [`Error::Api`](crate::Error::Api).
    pub async fn from_credentials(credentials: &Credentials) -> Result<Self> {
        Self::builder().build_with_credentials(credentials).await
    }

    /// API 2.0 (JSON). Erro [`Error::Config`] se o cliente foi criado sem `v2(app_id, app_key)`.
    ///
    /// # Errors
    ///
    /// [`Error::Config`](crate::Error::Config) se o cliente foi criado sem `.v2(app_id, app_key)`.
    pub fn v2(&self) -> Result<&UmovV2Client> {
        self.v2.as_ref().ok_or_else(|| {
            Error::Config("credenciais da API 2.0 não configuradas — use `.v2(app_id, app_key)` no builder".into())
        })
    }

    fn res<D, C, U, F>(&self, path: &str) -> Resource<D, C, U, F> {
        Resource::new(&self.v1, path)
    }

    // ---------- Pessoas ----------
    pub fn agents(&self) -> Agents {
        self.res("agent")
    }
    pub fn agent_types(&self) -> SimpleResource {
        self.res("agentType")
    }
    pub fn teams(&self) -> Teams {
        self.res("team")
    }
    pub fn team_types(&self) -> SimpleResource {
        self.res("teamType")
    }

    // ---------- Formulários (somente leitura) ----------
    pub fn activities(&self) -> Activities {
        self.res("activity")
    }
    pub fn sections(&self) -> Sections {
        self.res("section")
    }
    pub fn section_fields(&self) -> SectionFields {
        self.res("sectionField")
    }
    pub fn math_expressions(&self) -> ReadOnlySimple {
        self.res("mathExpression")
    }
    pub fn logical_expressions(&self) -> ReadOnlySimple {
        self.res("logicalExpression")
    }

    // ---------- Itens ----------
    pub fn items(&self) -> Items {
        self.res("item")
    }
    pub fn groups(&self) -> SimpleResource {
        self.res("group")
    }
    pub fn sub_groups(&self) -> SubGroups {
        self.res("subGroup")
    }
    pub fn item_categories(&self) -> SimpleResource {
        self.res("itemCategory")
    }
    /// Grafia `aditional` é da própria API.
    pub fn additional_info_items(&self) -> AdditionalInfoItems {
        self.res("aditionalInfoItem")
    }
    pub fn section_items(&self) -> SectionItems {
        self.res("sectionItem")
    }

    // ---------- Locais ----------
    pub fn service_locals(&self) -> ServiceLocals {
        self.res("serviceLocal")
    }
    pub fn service_local_types(&self) -> SimpleResource {
        self.res("serviceLocalType")
    }
    pub fn service_local_classifications(&self) -> SimpleResource {
        self.res("serviceLocalClassification")
    }
    pub fn local_3_dimensions(&self) -> SimpleResource {
        self.res("local3Dimension")
    }

    // ---------- Tarefas e execução ----------
    pub fn schedules(&self) -> Schedules {
        self.res("schedule")
    }
    pub fn activity_histories(&self) -> ActivityHistories {
        self.res("activityHistory")
    }
    pub fn geo_coordinates(&self) -> GeoCoordinates {
        self.res("geoCoordinate")
    }
    pub fn auditing(&self) -> Auditing {
        self.res("auditing")
    }

    // ---------- Rotas ----------
    pub fn itineraries(&self) -> Itineraries {
        self.res("itinerary")
    }

    // ---------- Vínculos ----------
    pub fn agent_activities(&self) -> LinkResource<crate::v1::types::AgentActivityCreate> {
        LinkResource::new(self.res("agentActivity"), "agentActivities")
    }
    pub fn schedule_items(&self) -> LinkResource<crate::v1::types::ScheduleItemCreate> {
        LinkResource::new(self.res("scheduleItem"), "scheduleItems")
    }
    pub fn section_sub_groups(&self) -> LinkResource<crate::v1::types::SectionSubGroupCreate> {
        LinkResource::new(self.res("sectionSubGroup"), "sectionSubGroups")
    }
    pub fn service_local_activities(&self) -> LinkResource<crate::v1::types::ServiceLocalActivityCreate> {
        LinkResource::new(self.res("serviceLocalActivity"), "serviceLocalActivities")
    }
    pub fn itinerary_activities(&self) -> LinkResource<crate::v1::types::ItineraryActivityCreate> {
        LinkResource::new(self.res("itineraryActivity"), "itineraryActivities")
    }
    pub fn itinerary_agents(&self) -> LinkResource<crate::v1::types::ItineraryAgentCreate> {
        LinkResource::new(self.res("itineraryAgent"), "itineraryAgents")
    }
    pub fn itinerary_service_locals(&self) -> LinkResource<crate::v1::types::ItineraryServiceLocalCreate> {
        LinkResource::new(self.res("itineraryServiceLocal"), "itineraryServiceLocals")
    }

    // ---------- Customizáveis ----------
    /// Custom fields de um registro: `custom_fields(CustomFieldOwner::Agent, 1544560)`.
    ///
    /// Na API v1, **listar, ler e gravar um campo (`set_value`) exigem o id do registro**; por
    /// altId do registro só o lote [`set_values`](crate::v1::resources::EntityCustomFields::set_values)
    /// existe (as outras rotas respondem 404). Validado contra a API real em 2026-12-18.
    pub fn custom_fields(&self, owner: CustomFieldOwner, r: impl Into<EntityRef>) -> EntityCustomFields {
        let r = r.into();
        let path = format!("{}/{}/customField", owner.as_str(), r.v1_path());
        Resource::with_root(&self.v1, &path, "customField").with_parent(r)
    }
    pub fn custom_entities(&self) -> CustomEntities {
        self.res("customEntity")
    }
    /// Mix de produtos (descoberto e cacheado na primeira chamada).
    pub fn mix(&self) -> &Mix {
        &self.mix
    }

    // ---------- Mensageria ----------
    pub fn messages(&self) -> Messages {
        Messages(Arc::clone(&self.v1))
    }
    pub fn push_notifications(&self) -> PushNotifications {
        PushNotifications(Arc::clone(&self.v1))
    }
    pub fn sms(&self) -> Sms {
        Sms(Arc::clone(&self.v1))
    }

    // ---------- Arquivos ----------
    pub fn import_files(&self) -> ImportFiles {
        ImportFiles(Arc::clone(&self.v1))
    }
    pub fn import_layouts(&self) -> ImportLayouts {
        ImportLayouts(self.res("importLayout"))
    }
    pub fn export_layouts(&self) -> ReadOnlySimple {
        self.res("exportLayout")
    }
}

/// Configuração do [`UmovClient`]. Pelo menos `api_key` (v1) ou `v2(...)` é obrigatório.
///
/// ```no_run
/// use std::time::Duration;
/// use umov::{PageSize, UmovClient};
///
/// # fn demo() -> umov::Result<()> {
/// let umov = UmovClient::builder()
///     .api_key("minha-api-key")
///     .v2(2, "minha-app-key")
///     .page_size(PageSize::P100)
///     .timeout(Duration::from_secs(60))
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Default, Clone)]
pub struct UmovClientBuilder {
    api_key: Option<String>,
    v2: Option<(String, String)>,
    base_url: Option<String>,
    v2_base_url: Option<String>,
    page_size: Option<PageSize>,
    http: HttpOptions,
}

impl UmovClientBuilder {
    /// Token da API v1: Center → Configurações → Integração → Token da API.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Credenciais da API 2.0 (fornecidas pelo suporte da uMov.me).
    pub fn v2(mut self, app_id: impl ToString, app_key: impl Into<String>) -> Self {
        self.v2 = Some((app_id.to_string(), app_key.into()));
        self
    }

    /// URL base da v1 (padrão `https://api.umov.me/CenterWeb/api`).
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// URL base da v2 (padrão `https://api.umov.me/v2`).
    pub fn v2_base_url(mut self, url: impl Into<String>) -> Self {
        self.v2_base_url = Some(url.into());
        self
    }

    /// Tamanho de página do SEU ambiente — elimina a requisição extra da detecção automática.
    pub fn page_size(mut self, size: PageSize) -> Self {
        self.page_size = Some(size);
        self
    }

    /// Padrão 4 (limite da uMov.me).
    pub fn requests_per_second(mut self, rps: f64) -> Self {
        self.http.requests_per_second = rps;
        self
    }

    /// Padrão 3.
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.http.max_retries = retries;
        self
    }

    /// Timeout por requisição (padrão 30s).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.http.timeout = timeout;
        self
    }

    /// Base do backoff exponencial (padrão 500ms).
    pub fn retry_base(mut self, base: Duration) -> Self {
        self.http.retry_base = base;
        self
    }

    /// Teto de espera para um `Retry-After` do servidor (padrão 60s).
    pub fn max_retry_delay(mut self, max: Duration) -> Self {
        self.http.max_retry_delay = max;
        self
    }

    /// Um `reqwest::Client` próprio (proxy, certificados, pool…).
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http.client = Some(client);
        self
    }

    /// # Errors
    ///
    /// [`Error::Config`](crate::Error::Config) se não houver `api_key` nem `.v2(app_id, app_key)`, ou se `app_id`/`app_key` estiverem vazios.
    pub fn build(self) -> Result<UmovClient> {
        if self.api_key.as_deref().is_none_or(str::is_empty) && self.v2.is_none() {
            return Err(Error::Config("UmovClient: `api_key` (v1) ou `v2(app_id, app_key)` é obrigatório".into()));
        }
        let v2 = match self.v2 {
            Some((app_id, app_key)) => Some(UmovV2Client::with_options(app_id, app_key, self.v2_base_url, &self.http)?),
            None => None,
        };
        // Sem api_key o transporte v1 existe mesmo assim: os recursos v1 devolvem
        // Error::Config no primeiro uso, em vez de o cliente inteiro falhar.
        let v1 = Arc::new(Transport::new(self.api_key, self.base_url, self.page_size, &self.http));
        let mix = Arc::new(Mix::new(Resource::new(&v1, "customEntity")));
        Ok(UmovClient { v1, v2, mix })
    }

    /// Obtém a api_key por login/senha (`POST /token.xml`) e constrói o cliente.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1. Login, senha ou domínio recusados viram [`Error::Api`](crate::Error::Api).
    /// - [`Error::Config`](crate::Error::Config) se não houver `api_key` nem `.v2(app_id, app_key)`, ou se `app_id`/`app_key` estiverem vazios.
    pub async fn build_with_credentials(mut self, credentials: &Credentials) -> Result<UmovClient> {
        let client = self.http.client.clone().unwrap_or_else(crate::http::default_client);
        self.api_key = Some(get_token_with(credentials, self.base_url.as_deref(), &client).await?);
        self.build()
    }
}
