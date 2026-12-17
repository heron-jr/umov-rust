//! Recursos da API 2.0, agrupados como no SDK TypeScript.

pub mod activities;
pub mod agents;
pub mod custom;
pub mod items;
pub mod itineraries;
pub mod locals;
pub mod platform;
pub mod tasks;
pub mod teams;

use std::sync::Arc;

use serde::Serialize;

use super::transport::TransportV2;
use super::types::V2Result;
use crate::{EntityRef, Result};

/// Caminho base de um recurso v2. Os métodos CRUD de cada recurso delegam para cá:
/// `create` → POST `/path` · `put`/`patch`/`remove` → `/path/{ref}`.
#[derive(Debug, Clone)]
pub(crate) struct Endpoint {
    pub t: Arc<TransportV2>,
    pub path: &'static str,
}

impl Endpoint {
    pub fn new(t: &Arc<TransportV2>, path: &'static str) -> Self {
        Self { t: Arc::clone(t), path }
    }

    /// `/path/{id}` ou `/path/alt-id/{alt}`.
    pub fn at(&self, r: impl Into<EntityRef>) -> String {
        format!("{}/{}", self.path, r.into().v2_path())
    }

    /// `/path/{id}` — rotas que a spec só expõe por id interno.
    pub fn at_id(&self, id: i64) -> String {
        format!("{}/{id}", self.path)
    }

    pub async fn create<B: Serialize + ?Sized>(&self, body: &B) -> Result<V2Result> {
        self.t.post(self.path, body).await
    }

    pub async fn put<B: Serialize + ?Sized>(&self, r: impl Into<EntityRef>, body: &B) -> Result<V2Result> {
        self.t.put(&self.at(r), body).await
    }

    pub async fn patch<B: Serialize + ?Sized>(&self, r: impl Into<EntityRef>, body: &B) -> Result<V2Result> {
        self.t.patch(&self.at(r), body).await
    }

    pub async fn remove(&self, r: impl Into<EntityRef>) -> Result<V2Result> {
        self.t.delete(&self.at(r)).await
    }
}
