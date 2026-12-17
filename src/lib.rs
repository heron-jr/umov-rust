//! # umov — SDK Rust para a uMov.me
//!
//! Cliente tipado para as duas APIs da uMov.me:
//!
//! - **API v1 (CenterWeb, XML)** — leitura e escrita. O XML é 100% interno: você fala com structs.
//! - **API 2.0 (JSON, headers `AppId`/`AppKey`)** — **só escrita** (não existe GET). O uso natural
//!   é ler pela v1 e escrever pela v2.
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
