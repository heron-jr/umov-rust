//! Formulários: atividades, seções, campos, tipos de atividade e fórmulas.

use std::sync::Arc;

use jiff::civil::Date;
use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::util::encode::encode_component;
use crate::v2::transport::{TransportV2, V2Method};
use crate::v2::types::{V2Bool, V2Image, V2Ref, V2Result};
use crate::{EntityRef, Result};

// ---------- DTOs (docs/api-v2-openapi.json#/definitions) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2AncestorActivityType {
    AllAncestorActivity,
    AtLeastOneAncestorActivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2BatchExecution {
    BatchExecutionAllowingTheChoiceOfTasksOfTheSameGroup,
    BatchExecutionForAllTasksTheSameGroup,
    BatchExecutionNotAllowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2CommunicationType {
    AskUser,
    MandatorySynchronize,
    NotSynchronize,
    Synchronize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ConfirmClose {
    No,
    Yes,
    YesAndShowDataForChecking,
    YesAndShowNotCollectedItems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ActivityExecutionType {
    FinishActivity,
    FinishSchedule,
    KeepOnPda,
    ValidationFormula,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SharingWays {
    NotSharingExecution,
    ShareDataByPublicLink,
    ShareDataOtherAppsUmovme,
    ShareImageOtherAppsMobile,
}

/// `showCancellationMsg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ShowCancellationMsg {
    No,
    Yes,
}

/// `structural` da atividade (na seção e no campo é `V2Bool`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ActivityStructural {
    Automatic,
    Manual,
}

/// `workJourney` da atividade — efeito da execução sobre a jornada do agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ActivityWorkJourney {
    BreakEnd,
    BreakStart,
    IgnoreUserDisponibility,
    JourneyEnd,
    JourneyStart,
    ValidateUserDisponibility,
}

/// `Contrato referente à entidade Activity no umov.me` — POST /activities, PATCH /activities/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Activity {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<V2Bool>,
    /// Vigência (yyyy-MM-dd).
    pub initial_effective_date: Option<Date>,
    pub final_effective_date: Option<Date>,
    pub display_order: Option<i64>,
    pub documentation: Option<String>,
    pub image: Option<V2Image>,
    pub itinerary_schedule: Option<V2Ref>,
    pub locked: Option<V2Bool>,
    /// Regras adicionais (JSON serializado).
    pub additional_rules: Option<String>,
    /// Regras de retroalimentação (JSON array serializado em string).
    pub retro_alimentation_rule: Option<String>,
    pub accelerated_execution: Option<V2Bool>,
    pub allow_history_search: Option<V2Bool>,
    /// '0' todas as impeditivas impedem · '1' uma já impede.
    pub ancestor_activity_impeditive_type: Option<String>,
    pub ancestor_activity_type: Option<V2AncestorActivityType>,
    pub batch_execution: Option<V2BatchExecution>,
    pub cancel_assured: Option<V2Bool>,
    #[serde(rename = "captureGPS")]
    pub capture_gps: Option<V2Bool>,
    #[serde(rename = "gpsisMandatory")]
    pub gps_is_mandatory: Option<V2Bool>,
    #[serde(rename = "confirmWithoutGPS")]
    pub confirm_without_gps: Option<V2Bool>,
    pub communication_type: Option<V2CommunicationType>,
    pub confirm_close: Option<V2ConfirmClose>,
    pub consider_on_journey: Option<V2Bool>,
    pub control_frequency_in_cycle: Option<V2Bool>,
    pub minimal_execution_in_cycle: Option<i64>,
    pub maximum_execution_in_cycle: Option<i64>,
    pub display_conference_screen: Option<V2Bool>,
    pub end_message: Option<String>,
    pub exclusive: Option<V2Bool>,
    pub execution_control: Option<V2Bool>,
    pub execution_online_only: Option<V2Bool>,
    pub execution_type: Option<V2ActivityExecutionType>,
    pub loop_execution: Option<V2Bool>,
    pub may_suspend_execution: Option<V2Bool>,
    pub negative_execution: Option<V2Bool>,
    pub radius_of_execution: Option<i64>,
    /// Dias da semana em que pode ser executada.
    pub monday: Option<V2Bool>,
    pub tuesday: Option<V2Bool>,
    pub wednesday: Option<V2Bool>,
    pub thursday: Option<V2Bool>,
    pub friday: Option<V2Bool>,
    pub saturday: Option<V2Bool>,
    pub sunday: Option<V2Bool>,
    pub take_pictures: Option<V2Bool>,
    pub take_audio: Option<V2Bool>,
    pub minimum_amount_pics: Option<i64>,
    pub maximum_amount_pics: Option<i64>,
    /// `1@Dica da foto 1;3@Dica da foto 3;`
    pub picture_tip: Option<String>,
    pub reports_execution_date: Option<V2Bool>,
    /// '0' não informa · '1' informa data · '2' informa data e hora.
    pub reports_mob_execution_date: Option<String>,
    pub sharing_ways: Option<V2SharingWays>,
    pub show_cancellation_msg: Option<V2ShowCancellationMsg>,
    pub shows_session_web_form: Option<V2Bool>,
    pub side_menu: Option<V2Bool>,
    pub side_menu_mandatory: Option<V2Bool>,
    pub message_side_menu: Option<String>,
    pub structural: Option<V2ActivityStructural>,
    pub function_structural: Option<String>,
    pub way_execution: Option<V2Bool>,
    pub work_journey: Option<V2ActivityWorkJourney>,
    pub insert_module: Option<String>,
    pub updated_module: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ActivityHistoryReportType {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2AudibleAlert {
    NeverSendAlertToMakeSearch,
    SendingAlertWhenItemDidntFind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2DisplayItemsInMobile {
    ItemsSection,
    ItemsSuggestedByGathering,
    ItemsTaskServiceLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ExecutionWayItem {
    SearchAndSelection,
    SearchBarCode,
    SearchOnly,
    SearchOnlyExecution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FinalizationIconSection {
    Default,
    Ecommerce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FindItemsByIdentifier {
    DescriptionContains,
    IdentifierContains,
    IdentifierDescriptionField,
    IdentifierExactOnly,
    IdentifierExactThenDescription,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2GroupingItemsTypeOnMobile {
    All,
    NoGrouping,
    OnlySubgroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ItemFillMode {
    AllItemsRequired,
    Free,
    Unique,
}

/// `mandatory` da seção (no campo é `V2Bool`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SectionMandatory {
    Mandatory,
    Optional,
    OptionalWithAlert,
}

/// `SIGNAL_ALL_ITENS` mantém a grafia da spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2MarkCompleteGroup {
    NotSignal,
    SignalAllItens,
    SignalSubgroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2MobileItemViewWay {
    Grid,
    List,
    MobileCommerce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2OrderItem {
    FormulaOrder,
    ItemDescription,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SearchModeItemsOnMobile {
    FullText,
    Like,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SeeItemsCollectedAutomatically {
    FilterCollectedItems,
    NotFilterCollectedItems,
    OnlyCollectedItems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TypeReadSearchItem {
    AllOptions,
    DataMatrix,
    LinearBarcode,
    NoReading,
    NoReadSearch,
    QrCode,
    UserDefinedMobile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2UseItem {
    AllItems,
    FixedMix,
    LocalActivityMix,
    LocalMix,
    LocationTypeMix,
    PersonMix,
    SelectedItems,
    SubgroupItems,
}

/// `Contrato referente à entidade Section no uMov.me` — /activities/{ref}/sections.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Section {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<V2Bool>,
    pub order: Option<i64>,
    pub documentation: Option<String>,
    pub image: Option<V2Image>,
    pub locked: Option<V2Bool>,
    /// Vínculo com a atividade (alternativas: `activity_id`/`activity_alternative_identifier`).
    pub activity: Option<V2Ref>,
    pub activity_id: Option<i64>,
    pub activity_alternative_identifier: Option<String>,
    pub section_id: Option<i64>,
    pub section_alternative_identifier: Option<String>,
    /// Para migração/atualização.
    pub old_section_id: Option<i64>,
    pub old_section_alternative_identifier: Option<String>,
    pub ancestor_section: Option<V2Ref>,
    pub activity_history_report_type: Option<V2ActivityHistoryReportType>,
    pub allow_change_view_mobile: Option<V2Bool>,
    pub allow_duplicate_items: Option<V2Bool>,
    pub audible_alert: Option<V2AudibleAlert>,
    pub auto_exec_unique_item_search: Option<V2Bool>,
    pub automatic_item_advance: Option<V2Bool>,
    pub automatic_section_advance: Option<V2Bool>,
    pub clean_filter_search_item: Option<V2Bool>,
    pub default_section: Option<V2Bool>,
    pub display_items_in_mobile: Option<V2DisplayItemsInMobile>,
    pub display_section: Option<V2Bool>,
    pub display_single_item: Option<V2Bool>,
    pub execution_way_item: Option<V2ExecutionWayItem>,
    pub finalization_icon_section: Option<V2FinalizationIconSection>,
    pub find_items_by_identifier: Option<V2FindItemsByIdentifier>,
    pub focus_on_first_editable_field: Option<V2Bool>,
    pub grouping_items_type_on_mobile: Option<V2GroupingItemsTypeOnMobile>,
    pub hide_group_subgroup_without_items: Option<V2Bool>,
    pub item_fill_mode: Option<V2ItemFillMode>,
    pub mandatory: Option<V2SectionMandatory>,
    pub mark_complete_group: Option<V2MarkCompleteGroup>,
    pub mobile_item_view_way: Option<V2MobileItemViewWay>,
    pub number_fields_quiz: Option<i64>,
    pub quiz_mode: Option<V2Bool>,
    pub order_item: Option<V2OrderItem>,
    pub order_item_report: Option<V2Bool>,
    pub payment_form: Option<V2Bool>,
    pub save_card_data: Option<V2Bool>,
    pub search_mode_items_on_mobile: Option<V2SearchModeItemsOnMobile>,
    pub see_items_collected_automatically: Option<V2SeeItemsCollectedAutomatically>,
    pub show_section_item_image: Option<V2Bool>,
    pub structural: Option<V2Bool>,
    pub structural_function: Option<String>,
    pub toggle_items: Option<V2Bool>,
    pub type_read_search_item: Option<V2TypeReadSearchItem>,
    pub use_item: Option<V2UseItem>,
    pub use_item_ids_cache: Option<V2Bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SectionFieldType {
    Address,
    Alphanumeric,
    Audio,
    Boolean,
    Date,
    Document,
    Geocoordinate,
    Image,
    Label,
    LinearDistance,
    List,
    Multimedia,
    Numeric,
    PaymentReceiver,
    Qualification,
    ReaderAlphanumeric,
    ReaderNumeric,
    Section,
    Time,
    Timer,
    Video,
    Webview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SectionFieldDataEntry {
    BarcodeCamera,
    BarcodeOrQrcodeCameraOrExternal,
    BarcodeOrQrcodeOrDatamatrixCamera,
    Draw,
    Gallery,
    Manual,
    ManualOrBarcode,
    ManualOrBarcodeOrQrcodeOrDatamatrix,
    ManualOrNfc,
    ManualOrQrcodeCamera,
    ManualWithStepper,
    Photo,
    PhotoAndGallery,
    QrcodeCamera,
    Signature,
    TimerAutomatic,
    TimerManual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SectionFieldSubType {
    Audio,
    ExternalConnector,
    Html,
    Image,
    ImageCarousel,
    Pdf,
    Url,
    Video,
    Xml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2CustomEntityOrderField {
    External,
    Internal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FieldMask {
    BrCurrency,
    Cnpj,
    Cpf,
    Decimal,
    LowercaseMask,
    Password,
    Phone,
    UppercaseMask,
    UsCurrency,
    WithoutMask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FontFormat {
    Bold,
    Italic,
    Regular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2FontSize {
    Large,
    Medium,
    Small,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ListType {
    Multiple,
    Ranking,
    Unique,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2SourceValue {
    Connector,
    Manual,
    UsingCustomEntity,
    UsingEntityListField,
    UsingEntityMultiValuedField,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ShowDataCollectedCenter {
    AlwaysShow,
    DoNotDisplay,
    OnlyDisplayWhenLoggedIn,
    OnlyShowWhenPublic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ShowValueInMobile {
    DoNotShow,
    ShowCollected,
    ShowPreview,
    ShowResultByFormula,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2UniqueField {
    NotUnique,
    UniqueInField,
    UniqueInSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2UrlViewType {
    Browser,
    Webview,
}

/// `Contrato referente à entidade SectionField no uMov.me` — /activities/{ref}/sections/{ref}/fields.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2SectionField {
    /// Só no PATCH.
    pub id: Option<i64>,
    pub description: Option<String>,
    pub label: Option<String>,
    pub alternative_identifier: Option<String>,
    pub old_section_field_alternative_identifier: Option<String>,
    pub active: Option<V2Bool>,
    pub order: Option<i64>,
    pub documentation: Option<String>,
    pub field_type: Option<V2SectionFieldType>,
    pub sub_type: Option<V2SectionFieldSubType>,
    /// Alias legado de `sub_type`.
    pub multimedia_type: Option<String>,
    /// Vínculo com atividade/seção (alternativas: ids e identificadores alternativos).
    pub activity: Option<V2Ref>,
    pub activity_id: Option<i64>,
    pub activity_alternative_identifier: Option<String>,
    pub section: Option<V2Ref>,
    pub section_id: Option<i64>,
    pub section_alternative_identifier: Option<String>,
    /// Referência a outra seção (`field_type: Section`).
    pub section_reference_id: Option<i64>,
    pub additional_rules: Option<String>,
    pub configurations: Option<String>,
    pub payload_request: Option<String>,
    pub connector_id: Option<i64>,
    pub custom_entity_id: Option<i64>,
    pub custom_entity_field_internal_value: Option<String>,
    pub custom_entity_field_external_value: Option<String>,
    pub custom_entity_order_field: Option<V2CustomEntityOrderField>,
    pub custom_field_reference_id: Option<i64>,
    pub decimal: Option<i64>,
    pub round_number: Option<V2Bool>,
    pub minsize: Option<i64>,
    pub maxsize: Option<i64>,
    pub mask: Option<V2FieldMask>,
    pub monetary_prefix: Option<String>,
    pub true_value: Option<String>,
    pub false_value: Option<String>,
    pub execute_at_items_screen: Option<V2Bool>,
    pub font_format: Option<V2FontFormat>,
    pub font_size: Option<V2FontSize>,
    pub hide_empty_field: Option<V2Bool>,
    pub list_items: Option<Vec<String>>,
    pub list_type: Option<V2ListType>,
    pub source_value: Option<V2SourceValue>,
    pub none_of_the_previous: Option<V2Bool>,
    pub random_order: Option<V2Bool>,
    pub show_multiple_check_list: Option<V2Bool>,
    pub locked: Option<V2Bool>,
    pub mandatory: Option<V2Bool>,
    pub nullable: Option<V2Bool>,
    pub validate_only_visible: Option<V2Bool>,
    pub visible: Option<V2Bool>,
    pub mobile_page_number: Option<String>,
    pub screen_index: Option<i64>,
    pub persistent: Option<V2Bool>,
    /// Grafia `Itens` mantida da spec.
    pub process_form_list_itens: Option<V2Bool>,
    pub share: Option<V2Bool>,
    pub show_data_collected: Option<V2Bool>,
    pub show_data_collected_center: Option<V2ShowDataCollectedCenter>,
    pub show_value_in_mobile: Option<V2ShowValueInMobile>,
    pub structural: Option<V2Bool>,
    pub type_of_data_entry: Option<V2SectionFieldDataEntry>,
    pub unique: Option<V2Bool>,
    pub unique_field: Option<V2UniqueField>,
    pub updatable: Option<V2Bool>,
    pub url_view_type: Option<V2UrlViewType>,
}

/// `Contrato para cópia de atividade` — POST /activities/copy. Origem por `activity_id` ou
/// `activity_alternative_identifier`.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ActivityCopy {
    pub new_description: String,
    pub activity_id: Option<i64>,
    pub activity_alternative_identifier: Option<String>,
    /// Ambiente de destino; default é o do token.
    pub target_client_id: Option<i64>,
}

impl V2ActivityCopy {
    /// Só `new_description` é obrigatório; informe a origem com `activity_id` ou
    /// `activity_alternative_identifier`.
    pub fn new(new_description: impl Into<String>) -> Self {
        Self {
            new_description: new_description.into(),
            activity_id: None,
            activity_alternative_identifier: None,
            target_client_id: None,
        }
    }
}

/// `Contrato para criação de atividade padrão` — POST|DELETE /activities/default.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2DefaultActivity {
    pub activity_id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

/// `Relacionamento de atividade antecessora/impeditiva` — informe `activity_id` ou `alternative_identifier`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ActivityRelation {
    pub activity_id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

/// Informação exibida na lista de tarefas. `CORPARATE_NAME` mantém a grafia da spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TaskListInfo {
    CorparateName,
    DescriptionLocal,
    LocationAddress,
    Observation,
    ScheduleType,
    StartDateTime,
}

/// `Contrato referente ao tipo de atividade no umov.me` — description obrigatório.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ActivityType {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<V2Bool>,
    pub display_order: Option<i64>,
    pub observation: Option<String>,
    pub image: Option<V2Image>,
    pub locked: Option<V2Bool>,
    pub origin_code: Option<i64>,
    pub calculate_distance_traveled: Option<V2Bool>,
    pub cancel_previous_day: Option<V2Bool>,
    pub content_schedule: Option<String>,
    pub form_displays_schedule: Option<String>,
    pub pda_task_order_format: Option<String>,
    pub way_to_display_activities: Option<String>,
    pub info_task_list_field1: Option<V2TaskListInfo>,
    pub info_task_list_field2: Option<V2TaskListInfo>,
    pub info_task_list_field3: Option<V2TaskListInfo>,
    pub info_task_list_field4: Option<V2TaskListInfo>,
    pub rotable: Option<V2Bool>,
    pub show_map: Option<V2Bool>,
    pub show_schedule_and_service_local_information: Option<V2Bool>,
    pub show_search: Option<V2Bool>,
    pub show_task: Option<V2Bool>,
    pub structural: Option<V2Bool>,
    pub structural_function: Option<String>,
    pub view_schedule_count: Option<V2Bool>,
}

/// `ExpressionElementDTO` — elemento da expressão de uma fórmula.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ExpressionElement {
    pub label: Option<String>,
    pub order: Option<i64>,
    /// Campo `type` da spec (`type` é palavra reservada em Rust).
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub value: Option<String>,
}

/// `FormulaDTO` — /formulas/valor/{tipo} e /formulas/validacao/{tipo}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Formula {
    pub active: Option<bool>,
    pub activity_id: Option<i64>,
    pub section_id: Option<i64>,
    pub section_field_id: Option<i64>,
    pub expression: Option<Vec<V2ExpressionElement>>,
    pub clear_all_fields: Option<bool>,
    pub convert_empty_values_to_zero: Option<bool>,
    pub documentation: Option<String>,
    pub emit_beep: Option<bool>,
    pub exec_formula_history: Option<bool>,
    pub execute_expression_visible_field: Option<bool>,
    pub false_result_mode: Option<i64>,
    pub moment: Option<i64>,
    pub operation_result_type: Option<String>,
    pub ordination: Option<i64>,
    pub validation_message: Option<String>,
}

// ---------- Paths ----------

/// `activities/{ref}/sections/{ref}` — forma regular (ambos com `alt-id/` quando altId).
fn section_path(act: &EntityRef, sec: &EntityRef) -> Result<String> {
    act.ensure_same_kind(sec, "activities/sections")?;
    Ok(format!("activities/{}/sections/{}", act.v2_path(), sec.v2_path()))
}

/// Caso especial do PATCH de seção: por altId a seção vai SEM o prefixo `alt-id/`.
fn section_patch_path(act: &EntityRef, sec: &EntityRef) -> Result<String> {
    act.ensure_same_kind(sec, "activities/sections")?;
    Ok(format!("activities/{}/sections/{}", act.v2_path(), sec.encoded_value()))
}

/// Caso especial do PATCH de campo: por altId é `field/{fAlt}` (singular, sem `alt-id/`);
/// por id é `fields/{id}`.
fn field_patch_path(act: &EntityRef, sec: &EntityRef, field: &EntityRef) -> Result<String> {
    sec.ensure_same_kind(field, "activities/sections/fields")?;
    let tail = match field {
        EntityRef::AltId(alt) => format!("field/{}", encode_component(alt)),
        EntityRef::Id(id) => format!("fields/{id}"),
    };
    Ok(format!("{}/{tail}", section_path(act, sec)?))
}

/// `activities/{ref}/sections/{ref}/{sub}/{ref}`.
fn section_link_path(sub: &str, act: &EntityRef, sec: &EntityRef, r: &EntityRef) -> Result<String> {
    sec.ensure_same_kind(r, &format!("activities/sections/{sub}"))?;
    Ok(format!("{}/{sub}/{}", section_path(act, sec)?, r.v2_path()))
}

/// `formulas/{valor|validacao}/{tipo}[/{id}]`.
fn formula_path(kind: &str, tipo: &str, id: Option<i64>) -> String {
    let base = format!("formulas/{kind}/{}", encode_component(tipo));
    match id {
        Some(id) => format!("{base}/{id}"),
        None => base,
    }
}

// ---------- Recursos ----------

/// `/activities`
#[derive(Debug, Clone)]
pub struct Activities(Endpoint);

impl Activities {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "activities"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Activity) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Activity) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// DELETE `/activities/alt-id/{alt}` — a spec só expõe por altId.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, alt_id: impl Into<String>) -> Result<V2Result> {
        self.0.remove(EntityRef::alt(alt_id)).await
    }

    /// POST `/activities/copy`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn copy(&self, body: &V2ActivityCopy) -> Result<V2Result> {
        self.0.t.post("activities/copy", body).await
    }

    /// POST `/activities/default`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn set_default(&self, body: &V2DefaultActivity) -> Result<V2Result> {
        self.0.t.post("activities/default", body).await
    }

    /// DELETE `/activities/default` (com body).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn unset_default(&self, body: &V2DefaultActivity) -> Result<V2Result> {
        self.0.t.delete_with_body("activities/default", body).await
    }

    /// `/activities/{id}/ancestors` — atividades antecessoras.
    pub fn ancestors(&self) -> ActivityRelations {
        ActivityRelations { t: Arc::clone(&self.0.t), sub: "ancestors" }
    }

    /// `/activities/{id}/impediments` — atividades impeditivas.
    pub fn impediments(&self) -> ActivityRelations {
        ActivityRelations { t: Arc::clone(&self.0.t), sub: "impediments" }
    }

    /// `/activities/{ref}/sections` — seções, campos e vínculos de itens/subgrupos.
    pub fn sections(&self) -> ActivitySections {
        ActivitySections { t: Arc::clone(&self.0.t) }
    }
}

/// `/activities/{id}/ancestors` e `/impediments` — só id na spec.
#[derive(Debug, Clone)]
pub struct ActivityRelations {
    t: Arc<TransportV2>,
    sub: &'static str,
}

impl ActivityRelations {
    fn path(&self, activity_id: i64) -> String {
        format!("activities/{activity_id}/{}", self.sub)
    }

    /// PUT — substitui a lista inteira.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn replace(&self, activity_id: i64, relations: &[V2ActivityRelation]) -> Result<V2Result> {
        self.t.put(&self.path(activity_id), relations).await
    }

    /// PATCH — adiciona um relacionamento.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, activity_id: i64, relation: &V2ActivityRelation) -> Result<V2Result> {
        self.t.patch(&self.path(activity_id), relation).await
    }

    /// DELETE `/{related_activity_id}`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, activity_id: i64, related_activity_id: i64) -> Result<V2Result> {
        self.t.delete(&format!("{}/{related_activity_id}", self.path(activity_id))).await
    }
}

/// `/activities/{ref}/sections`
#[derive(Debug, Clone)]
pub struct ActivitySections {
    t: Arc<TransportV2>,
}

impl ActivitySections {
    /// POST `/activities/{id}/sections` — só id na spec.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, activity_id: i64, body: &V2Section) -> Result<V2Result> {
        self.t.post(&format!("activities/{activity_id}/sections"), body).await
    }

    /// PATCH `/activities/{id}/sections/{id}` ou `/activities/alt-id/{a}/sections/{secAlt}`
    /// (seção sem `alt-id/`). As duas referências precisam ser do mesmo tipo.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn patch(
        &self,
        activity: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        body: &V2Section,
    ) -> Result<V2Result> {
        let path = section_patch_path(&activity.into(), &section.into())?;
        self.t.patch(&path, body).await
    }

    /// Campos da seção: `…/sections/{ref}/fields`.
    pub fn fields(&self) -> SectionFields {
        SectionFields { t: Arc::clone(&self.t) }
    }

    /// `…/sections/{ref}/items/{ref}`
    pub fn items(&self) -> SectionLinks {
        SectionLinks { t: Arc::clone(&self.t), sub: "items" }
    }

    /// `…/sections/{ref}/subgroups/{ref}`
    pub fn sub_groups(&self) -> SectionLinks {
        SectionLinks { t: Arc::clone(&self.t), sub: "subgroups" }
    }
}

/// `/activities/{ref}/sections/{ref}/fields`
#[derive(Debug, Clone)]
pub struct SectionFields {
    t: Arc<TransportV2>,
}

impl SectionFields {
    /// POST `…/sections/{ref}/fields`.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn create(
        &self,
        activity: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        body: &V2SectionField,
    ) -> Result<V2Result> {
        let path = format!("{}/fields", section_path(&activity.into(), &section.into())?);
        self.t.post(&path, body).await
    }

    /// PATCH `…/sections/{id}/fields/{id}` ou `…/sections/alt-id/{s}/field/{fAlt}` (singular, sem `alt-id/`).
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn patch(
        &self,
        activity: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        field: impl Into<EntityRef>,
        body: &V2SectionField,
    ) -> Result<V2Result> {
        let path = field_patch_path(&activity.into(), &section.into(), &field.into())?;
        self.t.patch(&path, body).await
    }
}

/// Vínculo seção × item/subgrupo: `/activities/{ref}/sections/{ref}/{items|subgroups}/{ref}`.
/// As três referências precisam ser do mesmo tipo.
#[derive(Debug, Clone)]
pub struct SectionLinks {
    t: Arc<TransportV2>,
    sub: &'static str,
}

impl SectionLinks {
    /// POST `…/sections/{ref}/{sub}/{ref}` (sem corpo).
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn add(
        &self,
        activity: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        r: impl Into<EntityRef>,
    ) -> Result<V2Result> {
        let path = section_link_path(self.sub, &activity.into(), &section.into(), &r.into())?;
        self.t.request_empty(V2Method::Post, &path).await
    }

    /// DELETE `…/sections/{ref}/{sub}/{ref}`.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn remove(
        &self,
        activity: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        r: impl Into<EntityRef>,
    ) -> Result<V2Result> {
        let path = section_link_path(self.sub, &activity.into(), &section.into(), &r.into())?;
        self.t.delete(&path).await
    }
}

/// `/activityType`
#[derive(Debug, Clone)]
pub struct ActivityTypes(Endpoint);

impl ActivityTypes {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "activityType"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2ActivityType) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2ActivityType) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.0.remove(r).await
    }
}

/// `/formulas` — fórmulas de valor e de validação.
#[derive(Debug, Clone)]
pub struct Formulas {
    t: Arc<TransportV2>,
}

impl Formulas {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self { t: Arc::clone(t) }
    }

    /// `/formulas/valor/{tipo}`
    pub fn value(&self) -> FormulaKind {
        FormulaKind { t: Arc::clone(&self.t), kind: "valor" }
    }

    /// `/formulas/validacao/{tipo}`
    pub fn validation(&self) -> FormulaKind {
        FormulaKind { t: Arc::clone(&self.t), kind: "validacao" }
    }
}

/// `/formulas/{valor|validacao}/{tipo}` — `tipo` é o segmento livre da rota.
#[derive(Debug, Clone)]
pub struct FormulaKind {
    t: Arc<TransportV2>,
    kind: &'static str,
}

impl FormulaKind {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, tipo: &str, body: &V2Formula) -> Result<V2Result> {
        self.t.post(&formula_path(self.kind, tipo, None), body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, tipo: &str, formula_id: i64, body: &V2Formula) -> Result<V2Result> {
        self.t.patch(&formula_path(self.kind, tipo, Some(formula_id)), body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, tipo: &str, formula_id: i64) -> Result<V2Result> {
        self.t.delete(&formula_path(self.kind, tipo, Some(formula_id))).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Error;

    #[test]
    fn atividade_usa_os_nomes_e_formatos_da_spec() {
        let body = V2Activity {
            capture_gps: Some(V2Bool::True),
            gps_is_mandatory: Some(V2Bool::False),
            confirm_without_gps: Some(V2Bool::True),
            initial_effective_date: Some(jiff::civil::date(2026, 1, 5)),
            batch_execution: Some(V2BatchExecution::BatchExecutionNotAllowed),
            confirm_close: Some(V2ConfirmClose::YesAndShowNotCollectedItems),
            sharing_ways: Some(V2SharingWays::ShareDataOtherAppsUmovme),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "captureGPS": "TRUE",
                "gpsisMandatory": "FALSE",
                "confirmWithoutGPS": "TRUE",
                "initialEffectiveDate": "2026-01-05",
                "batchExecution": "BATCH_EXECUTION_NOT_ALLOWED",
                "confirmClose": "YES_AND_SHOW_NOT_COLLECTED_ITEMS",
                "sharingWays": "SHARE_DATA_OTHER_APPS_UMOVME"
            })
        );
    }

    fn s<T: Serialize>(v: T) -> String {
        serde_json::to_string(&v).unwrap()
    }

    #[test]
    fn enums_mantem_a_grafia_da_spec() {
        assert_eq!(s(V2TaskListInfo::CorparateName), "\"CORPARATE_NAME\"");
        assert_eq!(s(V2MarkCompleteGroup::SignalAllItens), "\"SIGNAL_ALL_ITENS\"");
        assert_eq!(
            s(V2SectionFieldDataEntry::BarcodeOrQrcodeOrDatamatrixCamera),
            "\"BARCODE_OR_QRCODE_OR_DATAMATRIX_CAMERA\""
        );
        assert_eq!(s(V2TypeReadSearchItem::QrCode), "\"QR_CODE\"");
        assert_eq!(s(V2AudibleAlert::SendingAlertWhenItemDidntFind), "\"SENDING_ALERT_WHEN_ITEM_DIDNT_FIND\"");
        assert_eq!(s(V2FieldMask::BrCurrency), "\"BR_CURRENCY\"");
        assert_eq!(s(V2ActivityWorkJourney::IgnoreUserDisponibility), "\"IGNORE_USER_DISPONIBILITY\"");
    }

    #[test]
    fn campo_e_expressao_com_renomeacoes() {
        let field = V2SectionField {
            field_type: Some(V2SectionFieldType::LinearDistance),
            process_form_list_itens: Some(V2Bool::True),
            minsize: Some(1),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&field).unwrap(),
            json!({ "fieldType": "LINEAR_DISTANCE", "minsize": 1, "processFormListItens": "TRUE" })
        );
        let el = V2ExpressionElement { kind: Some("FIELD".into()), ..Default::default() };
        assert_eq!(serde_json::to_string(&el).unwrap(), r#"{"type":"FIELD"}"#);
    }

    #[test]
    fn copia_exige_nova_descricao() {
        let body = V2ActivityCopy { activity_id: Some(7), ..V2ActivityCopy::new("Cópia") };
        assert_eq!(serde_json::to_value(&body).unwrap(), json!({ "newDescription": "Cópia", "activityId": 7 }));
    }

    #[test]
    fn paths_de_secao_e_campo() {
        let (a, s) = (EntityRef::from("ATV 1"), EntityRef::from("SEC/1"));
        assert_eq!(section_path(&a, &s).unwrap(), "activities/alt-id/ATV%201/sections/alt-id/SEC%2F1");
        // PATCH de seção por altId: seção SEM `alt-id/`.
        assert_eq!(section_patch_path(&a, &s).unwrap(), "activities/alt-id/ATV%201/sections/SEC%2F1");
        assert_eq!(section_patch_path(&EntityRef::from(1), &EntityRef::from(2)).unwrap(), "activities/1/sections/2");
        // PATCH de campo: `field/{alt}` singular por altId, `fields/{id}` por id.
        assert_eq!(
            field_patch_path(&a, &s, &EntityRef::from("C 1")).unwrap(),
            "activities/alt-id/ATV%201/sections/alt-id/SEC%2F1/field/C%201"
        );
        assert_eq!(
            field_patch_path(&EntityRef::from(1), &EntityRef::from(2), &EntityRef::from(3)).unwrap(),
            "activities/1/sections/2/fields/3"
        );
        assert_eq!(
            section_link_path("subgroups", &EntityRef::from(1), &EntityRef::from(2), &EntityRef::from(3)).unwrap(),
            "activities/1/sections/2/subgroups/3"
        );
    }

    #[test]
    fn paths_recusam_referencias_mistas() {
        let (id, alt) = (EntityRef::from(1), EntityRef::from("x"));
        assert!(matches!(section_path(&id, &alt), Err(Error::InvalidInput(_))));
        assert!(matches!(section_patch_path(&alt, &id), Err(Error::InvalidInput(_))));
        assert!(matches!(field_patch_path(&id, &id, &alt), Err(Error::InvalidInput(_))));
        assert!(matches!(section_link_path("items", &id, &id, &alt), Err(Error::InvalidInput(_))));
    }

    #[test]
    fn path_de_formula_codifica_o_tipo() {
        assert_eq!(formula_path("valor", "a b", None), "formulas/valor/a%20b");
        assert_eq!(formula_path("validacao", "x", Some(9)), "formulas/validacao/x/9");
    }
}
