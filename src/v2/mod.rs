//! API 2.0 (JSON, headers `AppId`/`AppKey`): todas as operações da especificação oficial.
//!
//! A API 2.0 só tem operações de gravação; a uMov.me não oferece consultas nela. Quem também
//! tem a credencial da v1 consulta por lá (o mesmo registro tem o mesmo `id` nas duas APIs).
//! A cobertura, operação por operação, está em `docs/cobertura-v2.md`.
//!
//! - `create` → POST · `put` → PUT (substituição total) · `patch` → PATCH (parcial) · `remove` → DELETE.
//! - Vínculos (`/tasks/{ref}/activity/{ref}`…) exigem o MESMO tipo de referência dos dois lados.
//! - Rotas sem wrapper: use [`UmovV2Client::transport`] diretamente.
//!
//! Referência da API: `docs/reference/api-v2.md` e `docs/reference/api-v2-openapi.json`.

mod client;
mod link;
pub mod resources;
mod transport;
pub mod types;

pub use client::UmovV2Client;
pub use link::{BodyLink, Link};
pub use resources::{
    activities::*, agents::*, custom::*, items::*, itineraries::*, locals::*, platform::*, tasks::*, teams::*,
};
pub use transport::{TransportV2, V2Method};
pub use types::*;
