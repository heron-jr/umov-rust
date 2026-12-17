//! Cadastros customizáveis e suas entries.

use super::{CustomEntities, CustomEntityEntries};
use crate::util::encode::encode_component;
use crate::v1::envelope::ListStub;
use crate::v1::resource::{BatchSpec, Resource, upsert_batch};
use crate::v1::types::CustomEntityEntryCreate;
use crate::{EntityRef, Error, Result};

impl CustomEntities {
    /// Entries (registros) do cadastro `entity` — por id ou altId.
    /// Endereçar por altId habilita o `upsert_batch` das entries.
    pub fn entries(&self, entity: impl Into<EntityRef>) -> CustomEntityEntries {
        let entity = entity.into();
        let path = format!("customEntity/{}/customEntityEntry", entity.v1_path());
        Resource::with_root(&self.transport, &path, "customEntityEntry").with_parent(entity)
    }
}

impl CustomEntityEntries {
    /// Upsert em lote por alternativeIdentifier — ATÔMICO, máx. 100.
    /// A API só documenta o batch com o CADASTRO endereçado por altId.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `items` tiver mais de 100 itens (use a variante `_chunked`).
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se o cadastro não foi endereçado por altId (única forma documentada pela API).
    pub async fn upsert_batch(&self, items: &[CustomEntityEntryCreate]) -> Result<Vec<ListStub>> {
        self.batch(items, false).await
    }

    /// Divide em lotes de 100 enviados em sequência (cada lote atômico à parte).
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se o cadastro não foi endereçado por altId (única forma documentada pela API).
    pub async fn upsert_batch_chunked(&self, items: &[CustomEntityEntryCreate]) -> Result<Vec<ListStub>> {
        self.batch(items, true).await
    }

    async fn batch(&self, items: &[CustomEntityEntryCreate], chunked: bool) -> Result<Vec<ListStub>> {
        let Some(EntityRef::AltId(alt)) = &self.parent else {
            return Err(Error::InvalidInput(
                "upsert_batch de entries exige o cadastro por altId (forma documentada pela API)".into(),
            ));
        };
        let path = format!("customEntity/alternativeIdentifier/{}/customEntityEntries", encode_component(alt));
        let spec = BatchSpec { path: &path, wrapper: "customEntityEntries", item_root: "customEntityEntry", max: 100 };
        upsert_batch(&self.transport, spec, items, chunked).await
    }
}
