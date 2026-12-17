//! Plataforma / admin: mídia, parâmetros do sistema, aparência (white label) e feature toggles.

use std::sync::Arc;

use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::Result;
use crate::v2::transport::{Body, TransportV2, V2Method};
use crate::v2::types::{V2Bool, V2Document, V2MediaUpload, V2Ref, V2Result};

// ---------- DTOs (docs/api-v2-openapi.json#/definitions) ----------
//
// A entrada de `media().upload` (`V2MediaUpload`) fica em `v2::types`.

/// `Data object para o registro de tags de mídia` — POST /media/tags. `hpi_codigo` e `tags` obrigatórios.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2MediaTags {
    /// Identificador do histórico da mídia (hpi_codigo).
    pub hpi_codigo: i64,
    /// Registro em midiatags (mit_codigo); se omitido usa `hpi_codigo`.
    pub id: Option<i64>,
    pub tags: V2Document,
}

impl V2MediaTags {
    pub fn new(hpi_codigo: i64, tags: V2Document) -> Self {
        Self { hpi_codigo, id: None, tags }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2GroupTaskPda {
    GroupByActivityType,
    GroupFieldTen,
    GroupTaskDate,
    NoGroup,
}

/// `Data object de system parameters` — PATCH /systemParameters.
///
/// Os campos `Option<String>` com valores `'0'`, `'1'`… são enums numéricos em string na spec;
/// os significados estão em cada campo.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2SystemParameters {
    /// Dias que uma atividade sem tarefa fica no mobile.
    pub activity_with_no_task_duration_in_days: Option<i64>,
    /// '0' sem proximidade · '1' mais próximos do local · '2' …
    pub agent_task_selection: Option<String>,
    /// Regra de associação agente × equipe ('0' sem restrições … '3').
    pub agent_team_link: Option<String>,
    pub alert_new_schedule_on_mobile: Option<V2Bool>,
    /// Minutos entre sincronismos automáticos (0 desliga).
    pub automatic_sync_time: Option<i64>,
    pub background_sync: Option<V2Bool>,
    pub block_calendar_conflict: Option<V2Bool>,
    pub block_simultaneous_execution_on_mobile: Option<V2Bool>,
    pub calculate_distance_by_gps: Option<V2Bool>,
    pub can_create_task_on_mobile: Option<V2Bool>,
    pub can_edit_route: Option<V2Bool>,
    pub can_route_on_mobile: Option<V2Bool>,
    pub can_route_with_gmaps: Option<V2Bool>,
    pub consider_journey_in_routing: Option<V2Bool>,
    /// Conteúdo das tarefas ('0' lista com texto e imagem grande …).
    pub content_schedule: Option<String>,
    pub dashboard_exhibition_period: Option<i64>,
    /// Minutos para auto-refresh do dashboard (0 desliga).
    pub dashboard_refresh_interval: Option<i64>,
    pub date_time_auto_adjust: Option<V2Bool>,
    pub days_to_view_future_schedule_on_mobile: Option<i64>,
    pub delete_history_mobile: Option<V2Bool>,
    pub disconsider_time_window_in_routing: Option<V2Bool>,
    pub displays_first_task_data: Option<V2Bool>,
    pub displays_warning_activity_performed: Option<V2Bool>,
    /// HERE | INTERNAL.
    pub distance_matrix_provider: Option<String>,
    /// '1' menos veículos · '2' menos tempo · '3' menos distância.
    pub distribution_type: Option<String>,
    pub do_photo_sync_in_background: Option<V2Bool>,
    /// '0' execução livre · '1' segue prioridade · '2' …
    pub execute_tasks_by_priority: Option<String>,
    #[serde(rename = "exportGPSActivityUpdateFile")]
    pub export_gps_activity_update_file: Option<V2Bool>,
    /// Campo (físico ou custom field) agrupador da tarefa.
    pub field_groups_schedule: Option<String>,
    pub filter_returned_on_field: Option<V2Bool>,
    pub filter_unexecuted: Option<V2Bool>,
    /// Forma de visualização das tarefas no mobile ('0' definido pelo usuário …).
    pub form_displays_schedule: Option<String>,
    /// '0' por tarefa · '1' diária.
    pub frequency_control_unit: Option<String>,
    /// Timezone.
    pub geo_location: Option<String>,
    /// GOOGLE | HERE.
    pub geo_services_provider: Option<String>,
    /// GOOGLE | HERE.
    pub geo_services_provider_routing: Option<String>,
    /// Minutos de vida de uma geocoordenada coletada no mobile.
    pub geocoordinated_life_time: Option<i64>,
    pub geoposition_agent_resolve: Option<V2Bool>,
    pub gps_automatic_distance: Option<i64>,
    pub gps_min_automatic_distance: Option<i64>,
    /// Segundos para coleta automática de GPS.
    pub gps_time_tracking: Option<i64>,
    pub group_task_pda: Option<V2GroupTaskPda>,
    pub idiom: Option<V2Ref>,
    pub image_report_big_size: Option<V2Bool>,
    pub info_task_list_field1: Option<String>,
    pub info_task_list_field2: Option<String>,
    pub info_task_list_field3: Option<String>,
    pub info_task_list_field4: Option<String>,
    /// Item padrão para seções de item único.
    pub item_id: Option<i64>,
    #[serde(rename = "manuallyInsertGPS")]
    pub manually_insert_gps: Option<V2Bool>,
    pub max_grid_rows: Option<i64>,
    /// Precisão mínima tolerada (m) da coordenada capturada.
    pub min_precision_coordinates: Option<i64>,
    pub minimum_coordinate_execution: Option<i64>,
    pub mobile_task_search: Option<String>,
    /// Comportamento do sync quando a data/hora do PDA diverge do servidor.
    pub must_validate_date_time_pda: Option<i64>,
    pub password_policy: Option<V2Ref>,
    /// Horas de tolerância entre servidor e PDA.
    pub pda_hour_delay: Option<String>,
    /// '1' descrição do local · '2' endereço · '3' observação · '4' data.
    pub pda_task_format: Option<String>,
    /// '1' descrição do local · '2' endereço · '3' observação · '4' … · '5' …
    pub pda_task_order_format: Option<String>,
    /// '0' crescente · '1' decrescente.
    pub pda_task_order_type: Option<String>,
    /// `double` na spec.
    pub perimeter_task_routing: Option<f64>,
    /// '0' PNG · '1' JPG · '2' sem formato.
    pub photo_format: Option<String>,
    pub precision_provider_execution: Option<String>,
    pub provider_execution: Option<String>,
    pub provider_precision: Option<String>,
    pub provider_tracking: Option<String>,
    /// '0' última posição GPS · '1' endereço do agente.
    pub proximity_calculation: Option<String>,
    /// `double` na spec.
    pub proximity_search_perimeter: Option<f64>,
    /// 0–100.
    pub quality_photo: Option<i64>,
    /// ANY (sem trânsito) | NOW (com trânsito).
    pub routing_departure_mode: Option<String>,
    pub routing_process_duplicate_coordinates: Option<String>,
    /// '0' lista · '1' abas.
    pub schedule_grouping_type: Option<String>,
    /// '1' linear · '2' QRcode · '3' Datamatrix · '4' todos.
    pub search_mode_on_mobile_schedule: Option<String>,
    pub send_history_for_canceled_schedule: Option<V2Bool>,
    pub show_grouped_by_activity_type_on_mobile: Option<V2Bool>,
    pub show_integration_history_detail: Option<V2Bool>,
    pub show_print_schedule_data: Option<V2Bool>,
    pub show_task_counter_mobile: Option<V2Bool>,
    /// '1' 256px · '2' 512px · '3' 1024px.
    pub size_photo: Option<String>,
    pub smart_push_ios_app_id: Option<String>,
    pub storing_log_mobile: Option<V2Bool>,
    /// '0' não obrigatório · '1' obrigatório · '2' obrigatório se tiver rede.
    pub synchronism_change_every_day: Option<String>,
    /// Origem das atividades para novas tarefas ('1' agente · '2' local … '7').
    pub task_source_new_activity: Option<String>,
    /// Milissegundos de timeout da requisição de posicionamento (0 sem timeout).
    #[serde(rename = "timeoutGPS")]
    pub timeout_gps: Option<i64>,
    pub unique_alternative_identifier: Option<V2Bool>,
    pub unique_name_agent: Option<V2Bool>,
    /// '0' km · '1' milhas.
    pub unit_system: Option<String>,
    pub update_task_date_time_on_routing: Option<V2Bool>,
    /// '0' sem controle de ciclos/frequências · '1' · '2' …
    pub use_frequency_control_type: Option<String>,
    pub use_items_on_schedule: Option<V2Bool>,
    pub use_only_good_geo_precision: Option<V2Bool>,
    pub use_precision_distance_calculation: Option<V2Bool>,
    /// Carregamento das tarefas no roteirizador do mobile ('0' sem raio … '3').
    pub use_routing_radius: Option<String>,
    pub use_time_distance_routing: Option<V2Bool>,
    #[serde(rename = "useVRPlanner")]
    pub use_vr_planner: Option<V2Bool>,
    #[serde(rename = "useVRPlannerInServiceLocal")]
    pub use_vr_planner_in_service_local: Option<V2Bool>,
    /// Grafia `Staring` mantida da spec.
    pub validate_agent_availability_staring_schedule: Option<V2Bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ImageDimension {
    Body,
    Center,
    LayoutContent,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2LoginPositionType {
    Center,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2MenuIconsColor {
    Black,
    White,
}

/// `Data object para Aparência do sistema` — PATCH /appearances (white label).
/// A grafia `secundary` é a da spec.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Appearance {
    pub id: Option<i64>,
    pub site_title: Option<String>,
    #[serde(rename = "logoURL")]
    pub logo_url: Option<String>,
    pub favicon: Option<String>,
    #[serde(rename = "backgroundImageURL")]
    pub background_image_url: Option<String>,
    pub image_dimension: Option<V2ImageDimension>,
    pub login_position_type: Option<V2LoginPositionType>,
    pub hide_umov_me: Option<V2Bool>,
    pub show_field_type_icon: Option<V2Bool>,
    pub background_color: Option<String>,
    pub background_form_login_color: Option<String>,
    pub background_header_color: Option<String>,
    pub background_menu_buttons_color: Option<String>,
    pub primary_color: Option<String>,
    pub secundary_color: Option<String>,
    pub primary_text_color: Option<String>,
    pub text_form_login_color: Option<String>,
    pub primary_menu_text_color: Option<String>,
    pub secundary_menu_text_color: Option<String>,
    pub inactive_menu_text_color: Option<String>,
    pub menu_icons_color: Option<V2MenuIconsColor>,
    pub mobile_background_color: Option<String>,
    pub mobile_background_image: Option<String>,
    pub mobile_buttons_color_schema_code: Option<String>,
    pub mobile_footer_color: Option<String>,
    pub mobile_icons_color_schema_code: Option<String>,
    pub mobile_logo_one: Option<String>,
    pub mobile_logo_two: Option<String>,
    pub mobile_primary_color: Option<String>,
    pub mobile_secundary_color: Option<String>,
    pub mobile_tertiary_color: Option<String>,
    pub mobile_text_color: Option<String>,
}

/// Módulos da plataforma afetados por um feature toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FeatureToggleModule {
    Albieri,
    Android,
    #[serde(rename = "APIV1")]
    ApiV1,
    #[serde(rename = "APIV2_BUSINESS")]
    ApiV2Business,
    BookFotos,
    Cabral,
    Center,
    Geocoder,
    Importer,
    Ios,
    PainelGestao,
    Refill,
    RoutingMachine,
    Scheduler,
    Sync,
    #[serde(rename = "UDASHBOARD")]
    UDashboard,
    #[serde(rename = "UROUTING")]
    URouting,
    Watcher,
    Zeus,
}

/// `DTO para cadastro de feature toggle na plataforma umov.me` — POST /feature-toggle, PATCH /feature-toggle/{id}.
/// Na criação a spec marca `id, oldId, tag, description, sendToMobile, featureToggleModules` como obrigatórios.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2FeatureToggle {
    /// Id da tabela csv de feature toggles.
    pub id: Option<i64>,
    pub old_id: Option<i64>,
    /// TAG/nome usado nas aplicações.
    pub tag: Option<String>,
    pub description: Option<String>,
    pub active: Option<V2Bool>,
    pub send_to_mobile: Option<V2Bool>,
    pub feature_toggle_modules: Option<Vec<V2FeatureToggleModule>>,
}

// ---------- Paths ----------

/// `feature-toggle/{f}/client/{c}`
fn feature_client_path(feature_id: i64, client_id: i64) -> String {
    format!("feature-toggle/{feature_id}/client/{client_id}")
}

/// `feature-toggle/{f}/client/{c}/agent/{a}`
fn feature_agent_path(feature_id: i64, client_id: i64, agent_id: i64) -> String {
    format!("{}/agent/{agent_id}", feature_client_path(feature_id, client_id))
}

/// `feature-toggle/{f}/global`
fn feature_global_path(feature_id: i64) -> String {
    format!("feature-toggle/{feature_id}/global")
}

/// `feature-toggle/{f}/partner/{p}`
fn feature_partner_path(feature_id: i64, partner_id: i64) -> String {
    format!("feature-toggle/{feature_id}/partner/{partner_id}")
}

// ---------- Recursos ----------

/// `/media`
#[derive(Debug, Clone)]
pub struct Media(Endpoint);

impl Media {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "media"))
    }

    /// POST /media (multipart/form-data: `file`, `description`, `type`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn upload(&self, input: &V2MediaUpload) -> Result<V2Result> {
        self.0.t.send(V2Method::Post, self.0.path, Body::Multipart(input.clone())).await
    }

    /// POST /media/tags.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn tags(&self, body: &V2MediaTags) -> Result<V2Result> {
        self.0.t.post("media/tags", body).await
    }
}

/// `/systemParameters`
#[derive(Debug, Clone)]
pub struct SystemParameters(Endpoint);

impl SystemParameters {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "systemParameters"))
    }

    /// PATCH /systemParameters — só os campos enviados.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, body: &V2SystemParameters) -> Result<V2Result> {
        self.0.t.patch(self.0.path, body).await
    }
}

/// `/appearances`
#[derive(Debug, Clone)]
pub struct Appearances(Endpoint);

impl Appearances {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "appearances"))
    }

    /// PATCH /appearances — só os campos enviados.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, body: &V2Appearance) -> Result<V2Result> {
        self.0.t.patch(self.0.path, body).await
    }
}

/// `/feature-toggle`
#[derive(Debug, Clone)]
pub struct FeatureToggles(Endpoint);

impl FeatureToggles {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "feature-toggle"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2FeatureToggle) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// PATCH `/feature-toggle/{id}` — só id na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, id: i64, body: &V2FeatureToggle) -> Result<V2Result> {
        self.0.t.patch(&self.0.at_id(id), body).await
    }

    /// `/feature-toggle/{f}/client/{c}`
    pub fn client(&self) -> FeatureToggleClients {
        FeatureToggleClients { t: Arc::clone(&self.0.t) }
    }

    /// `/feature-toggle/{f}/client/{c}/agent/{a}`
    pub fn agent(&self) -> FeatureToggleAgents {
        FeatureToggleAgents { t: Arc::clone(&self.0.t) }
    }

    /// `/feature-toggle/{f}/global`
    pub fn global(&self) -> FeatureToggleGlobal {
        FeatureToggleGlobal { t: Arc::clone(&self.0.t) }
    }

    /// `/feature-toggle/{f}/partner/{p}`
    pub fn partner(&self) -> FeatureTogglePartners {
        FeatureTogglePartners { t: Arc::clone(&self.0.t) }
    }
}

/// `/feature-toggle/{f}/client/{c}` — liga/desliga o toggle para um ambiente (cliente).
#[derive(Debug, Clone)]
pub struct FeatureToggleClients {
    t: Arc<TransportV2>,
}

impl FeatureToggleClients {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, feature_id: i64, client_id: i64) -> Result<V2Result> {
        self.t.request_empty(V2Method::Post, &feature_client_path(feature_id, client_id)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, feature_id: i64, client_id: i64) -> Result<V2Result> {
        self.t.delete(&feature_client_path(feature_id, client_id)).await
    }
}

/// `/feature-toggle/{f}/client/{c}/agent/{a}` — liga/desliga o toggle para um agente.
#[derive(Debug, Clone)]
pub struct FeatureToggleAgents {
    t: Arc<TransportV2>,
}

impl FeatureToggleAgents {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, feature_id: i64, client_id: i64, agent_id: i64) -> Result<V2Result> {
        self.t.request_empty(V2Method::Post, &feature_agent_path(feature_id, client_id, agent_id)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, feature_id: i64, client_id: i64, agent_id: i64) -> Result<V2Result> {
        self.t.delete(&feature_agent_path(feature_id, client_id, agent_id)).await
    }
}

/// `/feature-toggle/{f}/global` — liga/desliga o toggle para toda a plataforma.
#[derive(Debug, Clone)]
pub struct FeatureToggleGlobal {
    t: Arc<TransportV2>,
}

impl FeatureToggleGlobal {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, feature_id: i64) -> Result<V2Result> {
        self.t.request_empty(V2Method::Post, &feature_global_path(feature_id)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, feature_id: i64) -> Result<V2Result> {
        self.t.delete(&feature_global_path(feature_id)).await
    }
}

/// `/feature-toggle/{f}/partner/{p}` — liga/desliga o toggle para um parceiro.
#[derive(Debug, Clone)]
pub struct FeatureTogglePartners {
    t: Arc<TransportV2>,
}

impl FeatureTogglePartners {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, feature_id: i64, partner_id: i64) -> Result<V2Result> {
        self.t.request_empty(V2Method::Post, &feature_partner_path(feature_id, partner_id)).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, feature_id: i64, partner_id: i64) -> Result<V2Result> {
        self.t.delete(&feature_partner_path(feature_id, partner_id)).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn parametros_do_sistema_usam_os_nomes_da_spec() {
        let body = V2SystemParameters {
            export_gps_activity_update_file: Some(V2Bool::True),
            manually_insert_gps: Some(V2Bool::False),
            timeout_gps: Some(5000),
            use_vr_planner: Some(V2Bool::True),
            use_vr_planner_in_service_local: Some(V2Bool::False),
            perimeter_task_routing: Some(1.5),
            photo_format: Some("1".into()),
            group_task_pda: Some(V2GroupTaskPda::GroupFieldTen),
            info_task_list_field1: Some("x".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "exportGPSActivityUpdateFile": "TRUE",
                "groupTaskPda": "GROUP_FIELD_TEN",
                "infoTaskListField1": "x",
                "manuallyInsertGPS": "FALSE",
                "perimeterTaskRouting": 1.5,
                "photoFormat": "1",
                "timeoutGPS": 5000,
                "useVRPlanner": "TRUE",
                "useVRPlannerInServiceLocal": "FALSE"
            })
        );
    }

    #[test]
    fn aparencia_com_urls_em_maiusculas() {
        let body = V2Appearance {
            logo_url: Some("https://x/logo.png".into()),
            background_image_url: Some("https://x/bg.png".into()),
            hide_umov_me: Some(V2Bool::True),
            image_dimension: Some(V2ImageDimension::LayoutContent),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "logoURL": "https://x/logo.png",
                "backgroundImageURL": "https://x/bg.png",
                "imageDimension": "LAYOUT_CONTENT",
                "hideUmovMe": "TRUE"
            })
        );
    }

    #[test]
    fn modulos_do_feature_toggle() {
        let body = V2FeatureToggle {
            tag: Some("NEW_SYNC".into()),
            send_to_mobile: Some(V2Bool::True),
            feature_toggle_modules: Some(vec![
                V2FeatureToggleModule::ApiV1,
                V2FeatureToggleModule::ApiV2Business,
                V2FeatureToggleModule::UDashboard,
                V2FeatureToggleModule::URouting,
                V2FeatureToggleModule::PainelGestao,
                V2FeatureToggleModule::BookFotos,
            ]),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "tag": "NEW_SYNC",
                "sendToMobile": "TRUE",
                "featureToggleModules": ["APIV1", "APIV2_BUSINESS", "UDASHBOARD", "UROUTING", "PAINEL_GESTAO", "BOOK_FOTOS"]
            })
        );
    }

    #[test]
    fn tags_de_midia() {
        let mut tags = V2Document::new();
        tags.insert("cor".into(), json!("azul"));
        assert_eq!(
            serde_json::to_value(V2MediaTags::new(10, tags)).unwrap(),
            json!({ "hpiCodigo": 10, "tags": { "cor": "azul" } })
        );
    }

    #[test]
    fn paths_do_feature_toggle() {
        assert_eq!(feature_client_path(1, 2), "feature-toggle/1/client/2");
        assert_eq!(feature_agent_path(1, 2, 3), "feature-toggle/1/client/2/agent/3");
        assert_eq!(feature_global_path(1), "feature-toggle/1/global");
        assert_eq!(feature_partner_path(1, 4), "feature-toggle/1/partner/4");
    }
}
