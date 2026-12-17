//! Operações extras de tarefas (schedules).

use serde::Serialize;
use serde_json::{Map, Value};

use super::Schedules;
use crate::util::datetime::format_date_time;
use crate::v1::envelope::{ListStub, parse_document};
use crate::v1::resource::{BatchSpec, Document, upsert_batch};
use crate::v1::types::{ScheduleCreate, ScheduleRoutingRequest, ScheduleSituation, ScheduleUpdate, SituationRef};
use crate::v1::xml::serialize_entity;
use crate::{EntityRef, Error, Result};

const BATCH: BatchSpec<'static> = BatchSpec { path: "schedules", wrapper: "schedules", item_root: "schedule", max: 50 };

/// Limite do roteirizador.
const MAX_ROUTING: usize = 50;

impl Schedules {
    /// Cancela a tarefa (situação 70). A API rejeita se ela já estiver executada (50) ou cancelada.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use umov::prelude::*;
    /// # async fn exemplo(umov: UmovClient) -> umov::Result<()> {
    /// umov.schedules().cancel("OS-123").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn cancel(&self, r: impl Into<EntityRef>) -> Result<()> {
        let update =
            ScheduleUpdate { situation: Some(SituationRef { id: ScheduleSituation::Cancelled }), ..Default::default() };
        self.update(r, &update).await
    }

    /// Upsert em lote por alternativeIdentifier — ATÔMICO, máx. **50** (limite de tarefas).
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `items` tiver mais de 50 itens (use a variante `_chunked`).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use umov::prelude::*;
    /// # async fn exemplo(umov: UmovClient) -> umov::Result<()> {
    /// let data = umov::jiff::civil::date(2026, 12, 18);
    /// let lote: Vec<ScheduleCreate> = ["OS-1", "OS-2"]
    ///     .into_iter()
    ///     .map(|alt| {
    ///         let mut t = ScheduleCreate::new("TEC-042", "LOJA-001", data, "08:00");
    ///         t.alternative_identifier = Some(alt.into());
    ///         t
    ///     })
    ///     .collect();
    /// let stubs = umov.schedules().upsert_batch(&lote).await?; // tudo ou nada
    /// println!("{} tarefas gravadas", stubs.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn upsert_batch(&self, items: &[ScheduleCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, BATCH, items, false).await
    }

    /// Divide em lotes de 50 enviados em sequência (cada lote atômico à parte).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn upsert_batch_chunked(&self, items: &[ScheduleCreate]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.transport, BATCH, items, true).await
    }

    /// Roteirizador: ordena até 50 tarefas por distância em linha reta a partir da origem.
    /// Todas precisam de GPS válido. Shape da resposta não documentado — devolve a árvore XML.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se houver mais de 50 tarefas.
    pub async fn route(&self, request: &ScheduleRoutingRequest) -> Result<Document> {
        if request.schedules.len() > MAX_ROUTING {
            return Err(Error::InvalidInput(format!(
                "scheduleRouting aceita no máximo {MAX_ROUTING} tarefas (recebeu {})",
                request.schedules.len()
            )));
        }
        let schedules = request
            .schedules
            .iter()
            .map(|s| {
                let mut node = match to_value(&s.schedule)? {
                    Value::Object(map) => map,
                    _ => Map::new(),
                };
                if !s.dependencies.is_empty() {
                    node.insert("dependencies".into(), serde_json::json!({ "schedule": to_value(&s.dependencies)? }));
                }
                Ok(Value::Object(node))
            })
            .collect::<Result<Vec<_>>>()?;

        let mut body = Map::new();
        let mut put = |key: &str, value: Option<Value>| {
            if let Some(v) = value {
                body.insert(key.to_owned(), v);
            }
        };
        put("route", request.route.map(Value::Bool));
        put("updateSchedules", request.update_schedules.map(Value::Bool));
        put("startTime", request.start_time.map(|t| Value::String(format_date_time(t))));
        put("estimate", request.estimate.map(Value::Bool));
        put("origin", Some(to_value(&request.origin)?));
        put("schedules", Some(serde_json::json!({ "schedule": schedules })));

        let xml = serialize_entity("scheduleRouting", &Value::Object(body))?;
        parse_document(&self.transport.post("scheduleRouting.xml", &xml).await?)
    }
}

fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value> {
    serde_json::to_value(value).map_err(|e| Error::InvalidInput(e.to_string()))
}
