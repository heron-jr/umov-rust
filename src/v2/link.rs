//! Vínculos da v2: `/{path}/{ref}/{sub}/{subRef}`.
//!
//! As duas referências precisam ser do mesmo tipo (id/id ou altId/altId) — a API não aceita
//! forma mista, e o SDK recusa antes de chamar.

use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;

use super::transport::{Body, TransportV2, V2Method};
use super::types::V2Result;
use crate::{EntityRef, Error, Result};

fn link_path(path: &str, sub: &str, r: &EntityRef, sub_ref: &EntityRef) -> Result<String> {
    r.ensure_same_kind(sub_ref, &format!("{path}/{sub}"))?;
    Ok(format!("{path}/{}/{sub}/{}", r.v2_path(), sub_ref.v2_path()))
}

fn json_body<B: Serialize>(body: &B) -> Result<Body> {
    serde_json::to_value(body).map(Body::Json).map_err(|e| Error::InvalidInput(e.to_string()))
}

/// Vínculo sem corpo: só `add` (POST) e `remove` (DELETE).
#[derive(Debug, Clone)]
pub struct Link {
    t: Arc<TransportV2>,
    path: &'static str,
    sub: &'static str,
}

impl Link {
    pub(crate) fn new(t: &Arc<TransportV2>, path: &'static str, sub: &'static str) -> Self {
        Self { t: Arc::clone(t), path, sub }
    }

    /// POST `/{path}/{ref}/{sub}/{subRef}`
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn exemplo(umov: umov::UmovClient) -> umov::Result<()> {
    /// // As duas referências do mesmo tipo: altId com altId (ou id com id).
    /// umov.v2()?.agents().activities().add("TEC-042", "ATV-VISITA").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn add(&self, r: impl Into<EntityRef>, sub_ref: impl Into<EntityRef>) -> Result<V2Result> {
        let path = link_path(self.path, self.sub, &r.into(), &sub_ref.into())?;
        self.t.send(V2Method::Post, &path, Body::None).await
    }

    /// DELETE `/{path}/{ref}/{sub}/{subRef}`
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn remove(&self, r: impl Into<EntityRef>, sub_ref: impl Into<EntityRef>) -> Result<V2Result> {
        let path = link_path(self.path, self.sub, &r.into(), &sub_ref.into())?;
        self.t.send(V2Method::Delete, &path, Body::None).await
    }
}

/// Vínculo com corpo `B`: `add` (corpo opcional), `remove` e `patch`.
#[derive(Debug)]
pub struct BodyLink<B> {
    t: Arc<TransportV2>,
    path: &'static str,
    sub: &'static str,
    _body: PhantomData<fn(B)>,
}

impl<B> Clone for BodyLink<B> {
    fn clone(&self) -> Self {
        Self { t: Arc::clone(&self.t), path: self.path, sub: self.sub, _body: PhantomData }
    }
}

impl<B: Serialize> BodyLink<B> {
    pub(crate) fn new(t: &Arc<TransportV2>, path: &'static str, sub: &'static str) -> Self {
        Self { t: Arc::clone(t), path, sub, _body: PhantomData }
    }

    fn path(&self, r: impl Into<EntityRef>, sub_ref: impl Into<EntityRef>) -> Result<String> {
        link_path(self.path, self.sub, &r.into(), &sub_ref.into())
    }

    /// POST `/{path}/{ref}/{sub}/{subRef}` — corpo opcional.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn add(
        &self,
        r: impl Into<EntityRef>,
        sub_ref: impl Into<EntityRef>,
        body: Option<&B>,
    ) -> Result<V2Result> {
        let path = self.path(r, sub_ref)?;
        let body = match body {
            Some(b) => json_body(b)?,
            None => Body::None,
        };
        self.t.send(V2Method::Post, &path, body).await
    }

    /// DELETE `/{path}/{ref}/{sub}/{subRef}`
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn remove(&self, r: impl Into<EntityRef>, sub_ref: impl Into<EntityRef>) -> Result<V2Result> {
        let path = self.path(r, sub_ref)?;
        self.t.send(V2Method::Delete, &path, Body::None).await
    }

    /// PATCH `/{path}/{ref}/{sub}/{subRef}`
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API 2.0.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se as referências misturarem id e altId (a API exige o mesmo tipo dos dois lados).
    pub async fn patch(&self, r: impl Into<EntityRef>, sub_ref: impl Into<EntityRef>, body: &B) -> Result<V2Result> {
        let path = self.path(r, sub_ref)?;
        self.t.send(V2Method::Patch, &path, json_body(body)?).await
    }

    /// PUT — exposto só pelos vínculos que a spec documenta com PUT (ver `tasks().items()`).
    pub(crate) async fn put_inner(
        &self,
        r: impl Into<EntityRef>,
        sub_ref: impl Into<EntityRef>,
        body: &B,
    ) -> Result<V2Result> {
        let path = self.path(r, sub_ref)?;
        self.t.send(V2Method::Put, &path, json_body(body)?).await
    }
}
