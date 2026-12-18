//! Vínculos (agente × atividade, tarefa × item, roteiro × local…).
//!
//! Leitura + upsert em lote atômico (e, em `sectionSubGroup`, criação/atualização avulsas).
//! `delete` e `delete_by_pair` só existem nos vínculos em que a API os documenta — garantido
//! pelo compilador através dos traits abaixo.

use std::marker::PhantomData;

use futures_util::stream::BoxStream;
use serde::Serialize;

use super::ReadOnly;
use crate::v1::envelope::parse_write_response;
use crate::v1::envelope::{ListPage, ListStub};
use crate::v1::resource::{BatchSpec, Document, upsert_batch};
use crate::v1::types::*;
use crate::v1::xml::serialize_entity;
use crate::{EntityRef, Error, Result};

/// Vínculo da v1, tipado pelo payload de criação `C`.
#[derive(Debug)]
pub struct LinkResource<C> {
    read: ReadOnly<Document, LinkFilters>,
    batch_path: &'static str,
    _payload: PhantomData<fn(C)>,
}

impl<C> Clone for LinkResource<C> {
    fn clone(&self) -> Self {
        Self { read: self.read.clone(), batch_path: self.batch_path, _payload: PhantomData }
    }
}

impl<C: Serialize> LinkResource<C> {
    pub(crate) fn new(read: ReadOnly<Document, LinkFilters>, batch_path: &'static str) -> Self {
        Self { read, batch_path, _payload: PhantomData }
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn list(&self, filters: &LinkFilters) -> Result<ListPage> {
        self.read.list(filters).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn list_page(&self, filters: &LinkFilters, page: u32) -> Result<ListPage> {
        self.read.list_page(filters, page).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn get(&self, r: impl Into<EntityRef>) -> Result<Document> {
        self.read.get(r).await
    }

    pub fn stream(&self, filters: LinkFilters) -> BoxStream<'static, Result<ListStub>> {
        self.read.stream(filters)
    }

    /// Upsert por alternativeIdentifier — ATÔMICO: qualquer erro aborta o lote inteiro. Máx. 100.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `items` tiver mais de 100 itens (use a variante `_chunked`).
    pub async fn upsert_batch(&self, items: &[C]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.read.transport, self.spec(), items, false).await
    }

    /// Divide em lotes de 100 enviados em sequência (cada lote atômico à parte).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn upsert_batch_chunked(&self, items: &[C]) -> Result<Vec<ListStub>> {
        upsert_batch(&self.read.transport, self.spec(), items, true).await
    }

    fn spec(&self) -> BatchSpec<'_> {
        BatchSpec { path: self.batch_path, wrapper: self.batch_path, item_root: &self.read.root, max: 100 }
    }

    async fn delete_path(&self, path: String) -> Result<()> {
        self.read.transport.delete(&path).await?;
        Ok(())
    }
}

mod sealed {
    pub trait Sealed {}
}

/// Vínculos que a API permite apagar por id interno. Selado: só o SDK implementa.
pub trait DeletableLink: sealed::Sealed {}

/// Vínculos de roteiro (itinerary × atividade/agente/local), com delete por par de altIds.
pub trait ItineraryLink: DeletableLink {
    /// Segmento da entidade vinculada no path do delete por par.
    const LINKED_SEGMENT: &'static str;
}

macro_rules! deletable {
    ($($t:ty),*) => {$(
        impl sealed::Sealed for $t {}
        impl DeletableLink for $t {}
    )*};
}
deletable!(
    ScheduleItemCreate,
    ServiceLocalActivityCreate,
    ItineraryActivityCreate,
    ItineraryAgentCreate,
    ItineraryServiceLocalCreate
);

impl ItineraryLink for ItineraryActivityCreate {
    const LINKED_SEGMENT: &'static str = "activity";
}
impl ItineraryLink for ItineraryAgentCreate {
    const LINKED_SEGMENT: &'static str = "agent";
}
impl ItineraryLink for ItineraryServiceLocalCreate {
    const LINKED_SEGMENT: &'static str = "serviceLocal";
}

impl<C: DeletableLink + Serialize> LinkResource<C> {
    /// DELETE por id interno do vínculo (a API não documenta DELETE por altId avulso).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn delete(&self, id: i64) -> Result<()> {
        self.delete_path(format!("{}/{id}.xml", self.read.path)).await
    }
}

impl LinkResource<ScheduleItemCreate> {
    /// DELETE pelo par de alternativeIdentifiers (tarefa + item).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn delete_by_pair(&self, schedule_alt_id: &str, item_alt_id: &str) -> Result<()> {
        let (s, i) = (EntityRef::alt(schedule_alt_id), EntityRef::alt(item_alt_id));
        self.delete_path(format!("scheduleItem/schedule/{}/item/{}.xml", s.encoded_value(), i.encoded_value())).await
    }
}

impl LinkResource<SectionSubGroupCreate> {
    /// Cria um vínculo avulso (`POST sectionSubGroup.xml`) e devolve o id interno.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn create(&self, payload: &SectionSubGroupCreate) -> Result<i64> {
        let xml = serialize_entity(&self.read.root, payload)?;
        let res = parse_write_response(&self.read.transport.post("sectionSubGroup.xml", &xml).await?)?;
        res.id.ok_or_else(|| Error::UnexpectedResponse("create de sectionSubGroup respondeu sem <resourceId>".into()))
    }

    /// Atualiza o vínculo endereçado pelo par (ids internos ou altIds — entram crus, sem o
    /// prefixo `alternativeIdentifier/`, como no [`delete_by_pair`](Self::delete_by_pair)).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn update_by_pair(
        &self,
        sub_group: impl Into<EntityRef>,
        section: impl Into<EntityRef>,
        payload: &SectionSubGroupUpdate,
    ) -> Result<()> {
        let (g, s) = (sub_group.into(), section.into());
        let xml = serialize_entity(&self.read.root, payload)?;
        let path = format!("sectionSubGroup/{}/{}.xml", g.encoded_value(), s.encoded_value());
        parse_write_response(&self.read.transport.post(&path, &xml).await?)?;
        Ok(())
    }

    /// DELETE pelo par (ids internos ou altIds — entram crus, sem o prefixo `alternativeIdentifier/`).
    /// É a única forma de apagar este vínculo.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn delete_by_pair(&self, sub_group: impl Into<EntityRef>, section: impl Into<EntityRef>) -> Result<()> {
        let (g, s) = (sub_group.into(), section.into());
        self.delete_path(format!("sectionSubGroup/{}/{}.xml", g.encoded_value(), s.encoded_value())).await
    }
}

impl<C: ItineraryLink + Serialize> LinkResource<C> {
    /// DELETE pelo par de alternativeIdentifiers (roteiro + entidade vinculada).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn delete_by_pair(&self, itinerary_alt_id: &str, linked_alt_id: &str) -> Result<()> {
        let (it, linked) = (EntityRef::alt(itinerary_alt_id), EntityRef::alt(linked_alt_id));
        self.delete_path(format!(
            "{}/itinerary/{}/{}/{}.xml",
            self.read.path,
            it.encoded_value(),
            C::LINKED_SEGMENT,
            linked.encoded_value()
        ))
        .await
    }
}
