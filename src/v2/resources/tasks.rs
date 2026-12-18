//! Tarefas, tipos de tarefa, programações (agendamentos) e geocoordenadas.

use std::sync::Arc;

use jiff::civil::Date;
use serde::Serialize;
use serde_with::skip_serializing_none;

use super::Endpoint;
use crate::v2::link::{BodyLink, Link};
use crate::v2::transport::TransportV2;
use crate::v2::types::{V2Bool, V2CustomField, V2Image, V2Ref, V2Result, V2ServiceLocalRelation};
use crate::{EntityRef, IdRef, Result};

// ---------- DTOs: tarefa ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TaskExecutionStatus {
    CancelledOrInactivated,
    Executed,
    NotExecuted,
    PendingExecution,
}

/// `NewTaskActivity` — item de `task_activities` e corpo de `/tasks/{ref}/activity/{ref}`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskActivity {
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub executed: Option<bool>,
    pub finalized: Option<bool>,
    pub execution_status: Option<V2TaskExecutionStatus>,
    pub hide_mobile: Option<V2Bool>,
    pub mandatory: Option<V2Bool>,
}

/// `NewTaskItem` — item de `task_items` e corpo de `/tasks/{ref}/item/{ref}`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskItem {
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub custom_fields: Option<Vec<V2CustomField>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TaskActivityOrigin {
    EnvironmentDefault,
    InformedActivities,
    MobileRoute,
    PersonDefault,
    ServiceLocalDefault,
    TaskType,
    TeamActivities,
    TeamAndLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2TeamExecution {
    AllCanExecute,
    DontExecuteForTeam,
    OnlyOneCanExecute,
}

/// `recurrenceConfiguration` da tarefa: a spec documenta como string JSON; aceita o objeto
/// tipado ou a string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum V2TaskRecurrence {
    Config(V2RecurrenceConfiguration),
    /// String JSON crua, enviada como está.
    Raw(String),
}

impl From<V2RecurrenceConfiguration> for V2TaskRecurrence {
    fn from(config: V2RecurrenceConfiguration) -> Self {
        Self::Config(config)
    }
}

impl From<String> for V2TaskRecurrence {
    fn from(raw: String) -> Self {
        Self::Raw(raw)
    }
}

impl From<&str> for V2TaskRecurrence {
    fn from(raw: &str) -> Self {
        Self::Raw(raw.to_owned())
    }
}

/// `Create Task` — POST|PUT /tasks, PUT|PATCH /tasks/{ref}.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Task {
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub agent: Option<V2Ref>,
    pub team: Option<V2Ref>,
    /// Obrigatório se `team` informado.
    pub team_execution_id: Option<V2TeamExecution>,
    pub service_local: Option<V2Ref>,
    pub service_local_origin: Option<V2Ref>,
    pub task_type: Option<V2Ref>,
    /// 20 preparação · 30 pendente · 40 em campo · 50 retornada · 70 cancelada.
    pub situation_id: Option<i64>,
    /// Alternativa a `situation_id` (`{ id: 30 }`).
    pub task_status: Option<V2Ref>,
    /// `yyyy-MM-dd`.
    pub initial_date: Option<Date>,
    /// HH:mm
    pub initial_hour: Option<String>,
    /// `yyyy-MM-dd`.
    pub final_date: Option<Date>,
    /// HH:mm
    pub final_hour: Option<String>,
    /// 0 = urgente.
    pub priority: Option<i64>,
    pub observation: Option<String>,
    pub negative_reason: Option<String>,
    pub group: Option<String>,
    pub route_plan: Option<String>,
    pub activity_origin_list: Option<Vec<V2TaskActivityOrigin>>,
    pub task_activities: Option<Vec<V2TaskActivity>>,
    pub task_items: Option<Vec<V2TaskItem>>,
    pub custom_fields: Option<Vec<V2CustomField>>,
    #[serde(rename = "customField1")]
    pub custom_field1: Option<String>,
    #[serde(rename = "customField2")]
    pub custom_field2: Option<String>,
    #[serde(rename = "customField3")]
    pub custom_field3: Option<String>,
    pub image: Option<V2Image>,
    /// A spec documenta como string JSON; aceita o objeto tipado ou a string.
    pub recurrence_configuration: Option<V2TaskRecurrence>,
    pub recreate_after_done: Option<bool>,
    pub send_notification: Option<bool>,
    pub send_situation_to_in_field: Option<bool>,
    pub change_local: Option<bool>,
    pub auto_finished: Option<bool>,
    pub skip_agent_journey_validation: Option<bool>,
    pub validate_date_time_execution: Option<bool>,
    pub verification_code: Option<String>,
    /// `double` na spec.
    pub capacity_consumption: Option<f64>,
    pub capacity_demand: Option<i64>,
    pub tolerance_before_start: Option<i64>,
    pub tolerance_after_start: Option<i64>,
    pub tolerance_before_end: Option<i64>,
    pub tolerance_after_end: Option<i64>,
    pub tolerance_block_before: Option<i64>,
    pub tolerance_block_after: Option<i64>,
    pub wait_time_on_field: Option<i64>,
}

/// Item de `fields` do [`V2TaskHistory`].
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskHistoryField {
    pub field_alternative_identifier: Option<String>,
    pub value: Option<String>,
}

/// `AddHistoryCommand` — POST /tasks/history.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskHistory {
    pub task_alternative_identifier: Option<String>,
    pub activity_alternative_identifier: Option<String>,
    pub fields: Option<Vec<V2TaskHistoryField>>,
}

/// `NewTaskPrioritizeDTO` — item do array de PATCH /tasks/prioritize.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskPrioritize {
    pub id: Option<i64>,
    pub priority: Option<i64>,
    /// `yyyy-MM-dd`.
    pub initial_date: Option<Date>,
    /// HH:mm
    pub initial_hour: Option<String>,
    /// `yyyy-MM-dd`.
    pub final_date: Option<Date>,
    /// HH:mm
    pub final_hour: Option<String>,
}

/// POST /tasks/recede — regride a situação (40→30, 30→20, 70→30).
/// Selecione as tarefas por UMA das formas: id, ids, altId ou altIds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum V2TaskRecede {
    /// `{ "id": 1 }`
    Id { id: i64 },
    /// `{ "ids": [1, 2] }`
    Ids { ids: Vec<i64> },
    /// `{ "alternativeIdentifier": "x" }`
    AltId { alternative_identifier: String },
    /// `{ "alternativeIdentifiers": ["x", "y"] }`
    AltIds { alternative_identifiers: Vec<String> },
}

/// Tarefas a transferir em [`V2TaskTransfer`]: por ids OU por altIds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum V2TaskTransferTasks {
    /// `{ "taskIds": [...] }`
    Ids { task_ids: Vec<i64> },
    /// `{ "taskAlternativeIdentifiers": [...] }`
    AltIds { task_alternative_identifiers: Vec<String> },
}

/// Agente de destino em [`V2TaskTransfer`]: por id OU por altId.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum V2TaskTransferDestination {
    /// `{ "destinationAgentId": 1 }`
    Id { destination_agent_id: i64 },
    /// `{ "destinationAgentAlternativeIdentifier": "x" }`
    AltId { destination_agent_alternative_identifier: String },
}

/// `TransferTaskDTO` — POST /tasks/transfer.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskTransfer {
    #[serde(flatten)]
    pub tasks: V2TaskTransferTasks,
    #[serde(flatten)]
    pub destination: V2TaskTransferDestination,
    /// `yyyy-MM-dd`.
    pub initial_date: Option<Date>,
}

impl V2TaskTransfer {
    pub fn new(tasks: V2TaskTransferTasks, destination: V2TaskTransferDestination) -> Self {
        Self { tasks, destination, initial_date: None }
    }
}

/// `CopyTaskDTO` — POST /tasks/copy.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskCopy {
    pub id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

// ---------- DTOs: tipo de tarefa ----------

/// `Contrato referente ao tipo de tarefa no umov.me` — `description` obrigatório na criação.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskType {
    pub description: Option<String>,
    pub alternative_identifier: Option<String>,
    pub active: Option<bool>,
    pub activities: Option<Vec<V2Ref>>,
    /// '1' sim · '0' não.
    pub allow_chat: Option<String>,
    pub allow_evaluation_job: Option<bool>,
    pub allow_task_creation_on_mobile: Option<bool>,
    pub delayed_start: Option<bool>,
    pub early_start: Option<bool>,
    pub early_end: Option<bool>,
    pub late_end: Option<bool>,
    pub mobile_routing: Option<bool>,
    pub multiple_locals_task: Option<bool>,
    pub multiple_people_task: Option<bool>,
    pub show_print_schedule_data: Option<bool>,
    pub skip_validate_wallet: Option<bool>,
}

/// `Contrato referente ao tipo de tarefa e atividade no umov.me` — POST /taskType/taskTypeActivity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskTypeActivityLink {
    pub activity: V2Ref,
    pub task_type: V2Ref,
}

impl V2TaskTypeActivityLink {
    pub fn new(activity: impl Into<V2Ref>, task_type: impl Into<V2Ref>) -> Self {
        Self { activity: activity.into(), task_type: task_type.into() }
    }
}

// ---------- DTOs: recorrência ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2RecurrenceEndsType {
    Date,
    Never,
    Occurrences,
}

/// `RecurrenceEndsConfiguration` (sem `domainEvents`/`validations`).
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2RecurrenceEnds {
    #[serde(rename = "type")]
    pub ends_type: Option<V2RecurrenceEndsType>,
    /// `yyyy-MM-dd`.
    pub date: Option<Date>,
    pub occurrences: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2RecurrenceUnit {
    Day,
    Month,
    Week,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2RecurrenceRepeatType {
    DayInMonth,
    WeekInMonth,
}

/// `RecurrenceRepeatConfiguration` (sem `domainEvents`/`validations`).
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2RecurrenceRepeat {
    pub value: Option<i64>,
    pub unit: Option<V2RecurrenceUnit>,
    #[serde(rename = "type")]
    pub repeat_type: Option<V2RecurrenceRepeatType>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2RecurrenceRepeatMode {
    Daily,
    Fixed,
    Monthly,
    Weekly,
}

/// `RecurrenceConfiguration` (sem `domainEvents`/`validations`).
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2RecurrenceConfiguration {
    pub repeat_mode: Option<V2RecurrenceRepeatMode>,
    pub repeat_every: Option<V2RecurrenceRepeat>,
    /// 1 = domingo … 7 = sábado (conforme exemplo da spec).
    pub weekdays: Option<Vec<i64>>,
    pub month_day: Option<i64>,
    pub monthly_repetition: Option<i64>,
    pub ends: Option<V2RecurrenceEnds>,
}

// ---------- DTOs: programação de tarefas ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ScheduleActivityOrigin {
    AgentActivities,
    AllActivities,
    ItineraryActivities,
    ScheduleTypeActivities,
    #[serde(rename = "SERVICELOCAL_ACTIVITIES")]
    ServiceLocalActivities,
    #[serde(rename = "SYSTEMPARAMETERS_ACTIVITIES")]
    SystemParametersActivities,
}

/// `agentRelationship` da [`V2TaskSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ScheduleAgentRelationship {
    AllAgents,
    SomeAgents,
    SomeTeams,
}

/// `repeatedLocals` da [`V2TaskSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2RepeatedLocals {
    Allow,
    Deny,
}

/// `validateTaskInField` da [`V2TaskSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum V2ValidateTaskInField {
    AlwaysCreate,
    NotValidate,
    ValidatePending,
}

/// `ServiceLocalRelationship` — aceita `service_local` aninhado ou o formato legado achatado.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskScheduleServiceLocal {
    pub service_local: Option<V2Ref>,
    pub service_local_id: Option<i64>,
    pub alternative_identifier: Option<String>,
    pub treatment_order: Option<i64>,
    /// HH:mm
    pub initial_hour: Option<String>,
    /// HH:mm
    pub final_hour: Option<String>,
}

/// `LocalTime` da spec — `executeConfiguration` da [`V2TaskSchedule`].
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2ExecuteConfiguration {
    pub hour: Option<String>,
    pub minute: Option<String>,
    pub second: Option<String>,
    pub nano: Option<i64>,
}

/// Item de `task_schedule_activities`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskScheduleActivity {
    pub activity: Option<V2Ref>,
    pub activity_id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

/// Item de `task_schedule_agents`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskScheduleAgent {
    pub agent: Option<V2Ref>,
    pub agent_id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

/// Item de `task_schedule_teams`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskScheduleTeam {
    pub team: Option<V2Ref>,
    pub team_id: Option<i64>,
    pub alternative_identifier: Option<String>,
}

/// `TaskSchedule` — POST /task-schedule, PUT|PATCH /task-schedule/{ref}.
/// Obrigatórios na criação: `active, activity_origin_list, agent_relationship, description,
/// initial_date, recurrence_configuration, task_schedule_service_locals`.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2TaskSchedule {
    pub alternative_identifier: Option<String>,
    pub description: Option<String>,
    pub active: Option<V2Bool>,
    /// `yyyy-MM-dd`.
    pub initial_date: Option<Date>,
    pub recurrence_configuration: Option<V2RecurrenceConfiguration>,
    pub agent_relationship: Option<V2ScheduleAgentRelationship>,
    pub activity_origin_list: Option<Vec<V2ScheduleActivityOrigin>>,
    /// '0' algumas pesquisas · '1' todas as pesquisas.
    pub activity_relation: Option<String>,
    pub create_schedule_service_local: Option<V2Bool>,
    pub exclusive: Option<V2Bool>,
    pub display_order: Option<i64>,
    /// `LocalTime` da spec.
    pub execute_configuration: Option<V2ExecuteConfiguration>,
    pub repeated_locals: Option<V2RepeatedLocals>,
    pub validate_task_in_field: Option<V2ValidateTaskInField>,
    pub team_execution: Option<V2TeamExecution>,
    pub schedule_type: Option<V2Ref>,
    pub task_type: Option<V2Ref>,
    pub task_type_id: Option<i64>,
    pub task_schedule_activities: Option<Vec<V2TaskScheduleActivity>>,
    pub task_schedule_agents: Option<Vec<V2TaskScheduleAgent>>,
    pub task_schedule_teams: Option<Vec<V2TaskScheduleTeam>>,
    pub task_schedule_service_locals: Option<Vec<V2TaskScheduleServiceLocal>>,
}

/// `DuplicateTaskSchedule` — POST /task-schedule/{ref}/duplicate (`description` obrigatório).
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2DuplicateTaskSchedule {
    pub description: String,
    pub alternative_identifier: Option<String>,
    /// Se omitida, usa a data inicial da programação de origem.
    pub initial_date: Option<Date>,
}

impl V2DuplicateTaskSchedule {
    pub fn new(description: impl Into<String>) -> Self {
        Self { description: description.into(), alternative_identifier: None, initial_date: None }
    }
}

// ---------- DTOs: geocoordenada ----------

/// `Contrato de escrita de uma geocoordenada no uMov.me` — POST /geocoordinate
/// (`agent_id`, `latitude`, `longitude` obrigatórios).
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2Geocoordinate {
    /// Referência ao agente (`{ id }` ou `{ alternativeIdentifier }`), apesar do nome.
    pub agent_id: Option<V2Ref>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    /// `yyyy-MM-dd`.
    pub date: Option<Date>,
    /// HHmmss
    pub hour: Option<String>,
    /// date-time ISO.
    pub date_hour: Option<String>,
    /// Só por id.
    pub history_id: Option<IdRef>,
    pub collected_of_precision: Option<i64>,
    pub gps_enabled: Option<i64>,
    pub network_enabled: Option<i64>,
    pub with_gps: Option<i64>,
    pub level_battery_mobile: Option<i64>,
    pub observation: Option<String>,
    pub provider: Option<String>,
    pub quantity_attempts: Option<i64>,
    /// Campo `type` na spec.
    #[serde(rename = "type")]
    pub coordinate_type: Option<i64>,
    pub valid_forecast: Option<V2Bool>,
}

// ---------- Recursos ----------

/// `/tasks`
#[derive(Debug, Clone)]
pub struct Tasks(Endpoint);

impl Tasks {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "tasks"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Task) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// PUT `/tasks` sem ref — upsert: cria a tarefa ou atualiza a existente, resolvendo a
    /// identificação pelo corpo (o `alternative_identifier`), no ambiente do `AppId`.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn upsert(&self, body: &V2Task) -> Result<V2Result> {
        self.0.t.put(self.0.path, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2Task) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2Task) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// `/tasks/{ref}/activity/{ref}` — refs do mesmo tipo (id/id ou altId/altId).
    pub fn activities(&self) -> BodyLink<V2TaskActivity> {
        BodyLink::new(&self.0.t, "tasks", "activity")
    }

    /// `/tasks/{ref}/item/{ref}` — refs do mesmo tipo. Único vínculo com `put`.
    pub fn items(&self) -> BodyLink<V2TaskItem> {
        BodyLink::new(&self.0.t, "tasks", "item")
    }

    /// POST /tasks/history — lança histórico de uma atividade da tarefa.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn history(&self, cmd: &V2TaskHistory) -> Result<V2Result> {
        self.0.t.post("tasks/history", cmd).await
    }

    /// PATCH /tasks/prioritize — reprioriza/reagenda em lote.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn prioritize(&self, items: &[V2TaskPrioritize]) -> Result<V2Result> {
        self.0.t.patch("tasks/prioritize", items).await
    }

    /// POST /tasks/recede — regride a situação (40→30, 30→20, 70→30).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn recede(&self, selection: &V2TaskRecede) -> Result<V2Result> {
        self.0.t.post("tasks/recede", selection).await
    }

    /// POST /tasks/transfer — transfere tarefas para outro agente.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn transfer(&self, dto: &V2TaskTransfer) -> Result<V2Result> {
        self.0.t.post("tasks/transfer", dto).await
    }

    /// POST /tasks/copy
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn copy(&self, body: &V2TaskCopy) -> Result<V2Result> {
        self.0.t.post("tasks/copy", body).await
    }
}

impl BodyLink<V2TaskItem> {
    /// PUT `/tasks/{ref}/item/{ref}` — único vínculo que a spec documenta com PUT.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(
        &self,
        task: impl Into<EntityRef>,
        item: impl Into<EntityRef>,
        body: &V2TaskItem,
    ) -> Result<V2Result> {
        self.put_inner(task, item, body).await
    }
}

/// `/taskType`
#[derive(Debug, Clone)]
pub struct TaskTypes(Endpoint);

impl TaskTypes {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "taskType"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2TaskType) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2TaskType) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2TaskType) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// A spec só expõe DELETE por identificador alternativo (`/taskType/alt-id/{altId}`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, alt_id: impl Into<String>) -> Result<V2Result> {
        self.0.t.delete(&task_type_alt_path(alt_id.into())).await
    }

    /// `/taskType/{ref}/activity/{ref}` — refs do mesmo tipo.
    pub fn activities(&self) -> TaskTypeActivities {
        TaskTypeActivities { t: Arc::clone(&self.0.t), link: Link::new(&self.0.t, "taskType", "activity") }
    }

    /// POST /taskType/taskTypeActivity
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn link_activity(&self, body: &V2TaskTypeActivityLink) -> Result<V2Result> {
        self.0.t.post("taskType/taskTypeActivity", body).await
    }

    /// DELETE /taskType/taskTypeActivity/{id} — id do vínculo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn unlink_activity(&self, id: i64) -> Result<V2Result> {
        self.0.t.delete(&unlink_activity_path(id)).await
    }
}

/// `/taskType/{ref}/activity/{ref}` — refs do mesmo tipo.
#[derive(Debug, Clone)]
pub struct TaskTypeActivities {
    t: Arc<TransportV2>,
    link: Link,
}

impl TaskTypeActivities {
    /// POST `/taskType/{ref}/activity/{ref}`
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn add(&self, task_type: impl Into<EntityRef>, activity: impl Into<EntityRef>) -> Result<V2Result> {
        self.link.add(task_type, activity).await
    }

    /// DELETE `/taskType/{ref}/activity/{ref}`
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove(&self, task_type: impl Into<EntityRef>, activity: impl Into<EntityRef>) -> Result<V2Result> {
        self.link.remove(task_type, activity).await
    }

    /// DELETE /taskType/{ref}/activities
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn remove_all(&self, task_type: impl Into<EntityRef>) -> Result<V2Result> {
        self.t.delete(&task_type_activities_path(&task_type.into())).await
    }
}

/// `/task-schedule`
#[derive(Debug, Clone)]
pub struct TaskSchedules(Endpoint);

impl TaskSchedules {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "task-schedule"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2TaskSchedule) -> Result<V2Result> {
        self.0.create(body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn put(&self, r: impl Into<EntityRef>, body: &V2TaskSchedule) -> Result<V2Result> {
        self.0.put(r, body).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn patch(&self, r: impl Into<EntityRef>, body: &V2TaskSchedule) -> Result<V2Result> {
        self.0.patch(r, body).await
    }

    /// POST /task-schedule/{ref}/duplicate
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn duplicate(&self, r: impl Into<EntityRef>, body: &V2DuplicateTaskSchedule) -> Result<V2Result> {
        self.0.t.post(&schedule_duplicate_path(&r.into()), body).await
    }

    /// `/task-schedule/{ref}/activity/{ref}` — refs do mesmo tipo.
    pub fn activities(&self) -> Link {
        Link::new(&self.0.t, "task-schedule", "activity")
    }

    /// `/task-schedule/{ref}/agent/{ref}` — refs do mesmo tipo.
    pub fn agents(&self) -> Link {
        Link::new(&self.0.t, "task-schedule", "agent")
    }

    /// `/task-schedule/{ref}/team/{ref}` — refs do mesmo tipo.
    pub fn teams(&self) -> Link {
        Link::new(&self.0.t, "task-schedule", "team")
    }

    /// `/task-schedule/{ref}/service-local/{ref}` — corpo opcional (ordem e janela de horário).
    pub fn service_locals(&self) -> BodyLink<V2ServiceLocalRelation> {
        BodyLink::new(&self.0.t, "task-schedule", "service-local")
    }
}

/// `/geocoordinate`
#[derive(Debug, Clone)]
pub struct Geocoordinates(Endpoint);

impl Geocoordinates {
    pub(crate) fn new(t: &Arc<TransportV2>) -> Self {
        Self(Endpoint::new(t, "geocoordinate"))
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    pub async fn create(&self, body: &V2Geocoordinate) -> Result<V2Result> {
        self.0.create(body).await
    }
}

// ---------- Caminhos especiais ----------

/// `taskType/alt-id/{alt}` — DELETE só existe por altId.
fn task_type_alt_path(alt_id: String) -> String {
    format!("taskType/{}", EntityRef::alt(alt_id).v2_path())
}

fn task_type_activities_path(task_type: &EntityRef) -> String {
    format!("taskType/{}/activities", task_type.v2_path())
}

fn unlink_activity_path(id: i64) -> String {
    format!("taskType/taskTypeActivity/{id}")
}

fn schedule_duplicate_path(schedule: &EntityRef) -> String {
    format!("task-schedule/{}/duplicate", schedule.v2_path())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn date(y: i16, m: i8, d: i8) -> Option<Date> {
        Some(jiff::civil::date(y, m, d))
    }

    #[test]
    fn caminhos_especiais() {
        assert_eq!(task_type_alt_path("TT 1".into()), "taskType/alt-id/TT%201");
        assert_eq!(task_type_activities_path(&EntityRef::from(4)), "taskType/4/activities");
        assert_eq!(task_type_activities_path(&EntityRef::from("TT")), "taskType/alt-id/TT/activities");
        assert_eq!(unlink_activity_path(12), "taskType/taskTypeActivity/12");
        assert_eq!(schedule_duplicate_path(&EntityRef::from("P/1")), "task-schedule/alt-id/P%2F1/duplicate");
        assert_eq!(schedule_duplicate_path(&EntityRef::from(5)), "task-schedule/5/duplicate");
    }

    #[test]
    fn tarefa_usa_os_nomes_e_datas_da_spec() {
        let body = V2Task {
            initial_date: date(2026, 11, 1),
            initial_hour: Some("08:00".into()),
            team_execution_id: Some(V2TeamExecution::OnlyOneCanExecute),
            custom_field1: Some("a".into()),
            custom_field3: Some("c".into()),
            send_situation_to_in_field: Some(true),
            activity_origin_list: Some(vec![V2TaskActivityOrigin::ServiceLocalDefault]),
            task_activities: Some(vec![V2TaskActivity {
                execution_status: Some(V2TaskExecutionStatus::CancelledOrInactivated),
                hide_mobile: Some(V2Bool::True),
                ..Default::default()
            }]),
            capacity_consumption: Some(1.5),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "teamExecutionId": "ONLY_ONE_CAN_EXECUTE",
                "initialDate": "2026-11-01",
                "initialHour": "08:00",
                "activityOriginList": ["SERVICE_LOCAL_DEFAULT"],
                "taskActivities": [{ "executionStatus": "CANCELLED_OR_INACTIVATED", "hideMobile": "TRUE" }],
                "customField1": "a",
                "customField3": "c",
                "sendSituationToInField": true,
                "capacityConsumption": 1.5
            })
        );
    }

    #[test]
    fn recorrencia_tipada_ou_string() {
        let config = V2RecurrenceConfiguration {
            repeat_mode: Some(V2RecurrenceRepeatMode::Weekly),
            repeat_every: Some(V2RecurrenceRepeat {
                value: Some(1),
                unit: Some(V2RecurrenceUnit::Week),
                repeat_type: Some(V2RecurrenceRepeatType::DayInMonth),
            }),
            weekdays: Some(vec![2, 4]),
            ends: Some(V2RecurrenceEnds {
                ends_type: Some(V2RecurrenceEndsType::Date),
                date: date(2026, 12, 31),
                ..Default::default()
            }),
            ..Default::default()
        };
        let typed = V2Task { recurrence_configuration: Some(config.into()), ..Default::default() };
        assert_eq!(
            serde_json::to_value(&typed).unwrap(),
            json!({ "recurrenceConfiguration": {
                "repeatMode": "WEEKLY",
                "repeatEvery": { "value": 1, "unit": "WEEK", "type": "DAY_IN_MONTH" },
                "weekdays": [2, 4],
                "ends": { "type": "DATE", "date": "2026-12-31" }
            }})
        );
        let raw = V2Task { recurrence_configuration: Some(r#"{"repeatMode":"DAILY"}"#.into()), ..Default::default() };
        assert_eq!(
            serde_json::to_value(&raw).unwrap(),
            json!({ "recurrenceConfiguration": "{\"repeatMode\":\"DAILY\"}" })
        );
    }

    #[test]
    fn recede_serializa_cada_forma() {
        let cases = [
            (V2TaskRecede::Id { id: 1 }, json!({ "id": 1 })),
            (V2TaskRecede::Ids { ids: vec![1, 2] }, json!({ "ids": [1, 2] })),
            (V2TaskRecede::AltId { alternative_identifier: "OS".into() }, json!({ "alternativeIdentifier": "OS" })),
            (
                V2TaskRecede::AltIds { alternative_identifiers: vec!["A".into(), "B".into()] },
                json!({ "alternativeIdentifiers": ["A", "B"] }),
            ),
        ];
        for (selection, expected) in cases {
            assert_eq!(serde_json::to_value(&selection).unwrap(), expected);
        }
    }

    #[test]
    fn transferencia_achata_as_unioes() {
        let by_id = V2TaskTransfer::new(
            V2TaskTransferTasks::Ids { task_ids: vec![10, 11] },
            V2TaskTransferDestination::Id { destination_agent_id: 7 },
        );
        assert_eq!(serde_json::to_value(&by_id).unwrap(), json!({ "taskIds": [10, 11], "destinationAgentId": 7 }));

        let by_alt = V2TaskTransfer {
            initial_date: date(2026, 11, 2),
            ..V2TaskTransfer::new(
                V2TaskTransferTasks::AltIds { task_alternative_identifiers: vec!["OS-1".into()] },
                V2TaskTransferDestination::AltId { destination_agent_alternative_identifier: "AG".into() },
            )
        };
        assert_eq!(
            serde_json::to_value(&by_alt).unwrap(),
            json!({
                "taskAlternativeIdentifiers": ["OS-1"],
                "destinationAgentAlternativeIdentifier": "AG",
                "initialDate": "2026-11-02"
            })
        );
    }

    #[test]
    fn priorizacao_vai_como_array() {
        let items =
            [V2TaskPrioritize { id: Some(1), priority: Some(0), final_date: date(2026, 1, 5), ..Default::default() }];
        assert_eq!(
            serde_json::to_value(items.as_slice()).unwrap(),
            json!([{ "id": 1, "priority": 0, "finalDate": "2026-01-05" }])
        );
    }

    #[test]
    fn programacao_usa_enums_e_estruturas_aninhadas() {
        let body = V2TaskSchedule {
            active: Some(V2Bool::True),
            agent_relationship: Some(V2ScheduleAgentRelationship::SomeTeams),
            activity_origin_list: Some(vec![
                V2ScheduleActivityOrigin::ServiceLocalActivities,
                V2ScheduleActivityOrigin::SystemParametersActivities,
                V2ScheduleActivityOrigin::ScheduleTypeActivities,
            ]),
            repeated_locals: Some(V2RepeatedLocals::Deny),
            validate_task_in_field: Some(V2ValidateTaskInField::ValidatePending),
            execute_configuration: Some(V2ExecuteConfiguration { hour: Some("08".into()), ..Default::default() }),
            task_schedule_teams: Some(vec![V2TaskScheduleTeam { team_id: Some(3), ..Default::default() }]),
            task_schedule_service_locals: Some(vec![V2TaskScheduleServiceLocal {
                service_local: Some(V2Ref::alt("L1")),
                ..Default::default()
            }]),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "active": "TRUE",
                "agentRelationship": "SOME_TEAMS",
                "activityOriginList": ["SERVICELOCAL_ACTIVITIES", "SYSTEMPARAMETERS_ACTIVITIES", "SCHEDULE_TYPE_ACTIVITIES"],
                "executeConfiguration": { "hour": "08" },
                "repeatedLocals": "DENY",
                "validateTaskInField": "VALIDATE_PENDING",
                "taskScheduleTeams": [{ "teamId": 3 }],
                "taskScheduleServiceLocals": [{ "serviceLocal": { "alternativeIdentifier": "L1" } }]
            })
        );
        let dup = V2DuplicateTaskSchedule { initial_date: date(2026, 3, 1), ..V2DuplicateTaskSchedule::new("Cópia") };
        assert_eq!(serde_json::to_value(&dup).unwrap(), json!({ "description": "Cópia", "initialDate": "2026-03-01" }));
    }

    #[test]
    fn geocoordenada_e_vinculo_de_tipo() {
        let geo = V2Geocoordinate {
            agent_id: Some(V2Ref::alt("AG")),
            latitude: Some(-30.04),
            longitude: Some(-51.17),
            date: date(2026, 11, 1),
            history_id: Some(IdRef { id: 9 }),
            coordinate_type: Some(1),
            valid_forecast: Some(V2Bool::False),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&geo).unwrap(),
            json!({
                "agentId": { "alternativeIdentifier": "AG" },
                "latitude": -30.04,
                "longitude": -51.17,
                "date": "2026-11-01",
                "historyId": { "id": 9 },
                "type": 1,
                "validForecast": "FALSE"
            })
        );
        let link = V2TaskTypeActivityLink::new(1, "TT");
        assert_eq!(
            serde_json::to_value(&link).unwrap(),
            json!({ "activity": { "id": 1 }, "taskType": { "alternativeIdentifier": "TT" } })
        );
    }
}
