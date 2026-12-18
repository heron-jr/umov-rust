//! # umov — SDK Rust para a uMov.me
//!
//! SDK de integração com a uMov.me. Cobre toda a funcionalidade das duas APIs, e você escolhe
//! qual usar conforme as credenciais que tem: só a v1, só a 2.0 ou as duas no mesmo cliente.
//!
//! - **API v1 (CenterWeb, XML)**, com `apiKey`: consulta e gravação. O XML é interno ao SDK;
//!   você trabalha com structs. Recursos ficam direto no cliente: `umov.agents()`.
//! - **API 2.0 (JSON)**, com `AppId` + `AppKey`: gravação (POST, PUT, PATCH, DELETE). A uMov.me
//!   não oferece consultas nesta API. Recursos ficam em [`UmovClient::v2`]: `umov.v2()?.agents()`.
//!
//! ```no_run
//! # async fn configs(api_key: String, app_id: i64, app_key: String) -> umov::Result<()> {
//! use umov::UmovClient;
//!
//! let so_v1 = UmovClient::new(api_key.clone())?;
//! let so_v2 = UmovClient::builder().v2(app_id, app_key.clone()).build()?;
//! let as_duas = UmovClient::builder().api_key(api_key).v2(app_id, app_key).build()?;
//! # let _ = (so_v1, so_v2, as_duas);
//! # Ok(())
//! # }
//! ```
//!
//! Exemplo com a v1:
//!
//! ```no_run
//! use umov::prelude::*;
//!
//! # async fn demo() -> umov::Result<()> {
//! let umov = UmovClient::new("minha-api-key")?;
//!
//! // Detalhe por id interno (número) ou alternativeIdentifier (texto)
//! let agent = umov.agents().get("TEC-042").await?;
//! println!("{} — {}", agent.id, agent.name);
//!
//! // Listagem auto-paginada, já hidratada (resolve o N+1 da API)
//! let filtros = ScheduleFilters { situation: Some(50), ..Default::default() };
//! let mut tarefas = umov.schedules().stream_hydrated(filtros);
//! while let Some(tarefa) = tarefas.try_next().await? {
//!     println!("{} {:?}", tarefa.id, tarefa.date);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Comportamentos embutidos: rate limit de 4 req/s, retry com backoff em 429 (e em 504/rede só para
//! métodos idempotentes), redação de credenciais em logs/erros e erros tipados ([`Error`]).

mod client;
mod error;
mod http;
mod refs;
mod secret;
mod util;

pub mod v1;
pub mod v2;
pub mod webhook;

pub use client::{UmovClient, UmovClientBuilder};
pub use error::{Api, ApiError, ApiErrorKind, Error, Result};
pub use refs::{AltIdRef, EntityRef, IdRef, RelationRef};
pub use secret::Secret;
pub use util::datetime::{format_date, format_date_time};
pub use v1::PageSize;
pub use v2::UmovV2Client;

/// O crate de datas usado nos tipos do SDK, reexportado para você não precisar adicioná-lo
/// (nem acertar a versão) no seu `Cargo.toml`.
///
/// Os campos de data usam [`jiff::civil::Date`] e os de data e hora, [`jiff::civil::DateTime`]:
/// ambos sem fuso, que é o que a uMov.me espera (horário local do ambiente).
///
/// ```
/// use umov::jiff::civil::date;
///
/// let dia = date(2026, 8, 1);       // 2026-08-01
/// let momento = dia.at(9, 30, 0, 0); // 2026-08-01 09:30:00
/// # let _ = momento;
/// ```
pub use jiff;

/// Importações do dia a dia: `use umov::prelude::*;`.
///
/// Traz o cliente, as referências, os tipos de domínio da v1 e as extensões de stream
/// (`try_next`, `try_collect`…) necessárias para consumir as listagens paginadas.
pub mod prelude {
    pub use crate::v1::types::*;
    pub use crate::{EntityRef, Error, RelationRef, Result, Secret, UmovClient, UmovV2Client};
    pub use futures_util::{StreamExt, TryStreamExt};
}
