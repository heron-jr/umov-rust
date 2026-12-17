//! API v1 (CenterWeb, XML) — leitura e escrita.
//!
//! O XML nunca aparece na sua frente: payloads são structs `Serialize` convertidas para o XML
//! da API, e respostas são convertidas de volta para structs `Deserialize`.
//!
//! Peças principais:
//! - [`Resource`]: o recurso genérico (`list`, `get`, `stream`, `create`, `update`…), reaproveitado
//!   por quase todas as entidades.
//! - [`types`]: os tipos de domínio (detalhes, payloads de escrita e filtros).
//! - [`resources`]: recursos com operações extras (tarefas, equipes, vínculos, mensageria…).

mod envelope;
mod pagination;
mod resource;
pub mod resources;
pub(crate) mod token;
pub(crate) mod transport;
pub mod types;
pub(crate) mod xml;

pub use envelope::{ListPage, ListStub};
pub use resource::{Document, NoWrite, Resource};
pub use token::{Credentials, get_token};
pub use transport::PageSize;
pub use xml::decode_custom_field_name;
