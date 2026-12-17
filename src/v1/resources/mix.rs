//! Mix de produtos.
//!
//! A uMov.me implementa o Mix como 3 custom entities auto-geradas (`structuralFunction=mix`):
//! Tipo de Mix, Mix e Itens do Mix. Os ids variam por ambiente, então o SDK os descobre na
//! primeira chamada e guarda em cache. Uma falha NÃO fica em cache: a próxima chamada tenta de novo.

use tokio::sync::Mutex;

use super::{CustomEntities, CustomEntityEntries};
use crate::v1::envelope::ListPage;
use crate::v1::types::{CustomEntity, CustomEntityFilters, SimpleEntityFilters};
use crate::{EntityRef, Error, Result};

#[derive(Debug, Clone)]
struct Discovered {
    types: EntityRef,
    mixes: EntityRef,
    items: EntityRef,
}

/// Acesso ao Mix de produtos (`umov.mix()`).
#[derive(Debug)]
pub struct Mix {
    entities: CustomEntities,
    // Mutex assíncrono: segura o lock durante a descoberta (que faz requisições), então
    // chamadas concorrentes esperam a primeira em vez de descobrir em duplicidade.
    cache: Mutex<Option<Discovered>>,
}

impl Mix {
    pub(crate) fn new(entities: CustomEntities) -> Self {
        Self { entities, cache: Mutex::new(None) }
    }

    /// Entries do cadastro Tipo de Mix (MIXTYPE).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn types(&self) -> Result<CustomEntityEntries> {
        Ok(self.entities.entries(self.discover().await?.types))
    }

    /// Entries do cadastro Mix (MIX).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn mixes(&self) -> Result<CustomEntityEntries> {
        Ok(self.entities.entries(self.discover().await?.mixes))
    }

    /// Entries do cadastro Itens do Mix (MIXITEM).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn items(&self) -> Result<CustomEntityEntries> {
        Ok(self.entities.entries(self.discover().await?.items))
    }

    /// Itens de um mix específico (filtro pelo custom field `mixItem_mix`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn items_of_mix(&self, mix_record_id: i64) -> Result<ListPage> {
        let mut filters = SimpleEntityFilters::default();
        filters.raw.insert("mixItem_mix".into(), mix_record_id.to_string());
        self.items().await?.list(&filters).await
    }

    async fn discover(&self) -> Result<Discovered> {
        let mut cache = self.cache.lock().await;
        if let Some(found) = cache.as_ref() {
            return Ok(found.clone());
        }
        let filters = CustomEntityFilters { structural_function: Some("mix".into()), ..Default::default() };
        let page = self.entities.list(&filters).await?;
        let mut details = Vec::with_capacity(page.entries.len());
        for stub in &page.entries {
            details.push(self.entities.get(stub.id).await?);
        }
        let found = classify(&details)?;
        *cache = Some(found.clone());
        Ok(found)
    }
}

fn classify(details: &[CustomEntity]) -> Result<Discovered> {
    let desc = |d: &CustomEntity| d.description.clone().unwrap_or_default().to_lowercase();
    let types = details.iter().find(|d| ["tipo", "type"].iter().any(|p| desc(d).contains(p)));
    let items = details.iter().find(|d| ["item", "itens", "itns"].iter().any(|p| desc(d).contains(p)));
    let mixes = details.iter().find(|d| Some(d.id) != types.map(|t| t.id) && Some(d.id) != items.map(|i| i.id));

    match (types, mixes, items) {
        (Some(t), Some(m), Some(i)) => {
            Ok(Discovered { types: entity_ref(t), mixes: entity_ref(m), items: entity_ref(i) })
        }
        _ => {
            let names: Vec<_> = details.iter().filter_map(|d| d.description.as_deref()).collect();
            Err(Error::UnexpectedResponse(format!(
                "Mix não configurado neste ambiente: esperava 3 custom entities com structuralFunction=mix, \
                 encontrei {} ({})",
                details.len(),
                if names.is_empty() { "nenhuma".to_owned() } else { names.join(", ") }
            )))
        }
    }
}

/// altId habilita o `upsert_batch` das entries; o id é o fallback.
fn entity_ref(d: &CustomEntity) -> EntityRef {
    match d.alternative_identifier.as_deref().filter(|a| !a.is_empty()) {
        Some(alt) => EntityRef::alt(alt),
        None => EntityRef::Id(d.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(id: i64, description: &str, alt: Option<&str>) -> CustomEntity {
        serde_json::from_value(
            serde_json::json!({ "id": id, "description": description, "alternativeIdentifier": alt }),
        )
        .unwrap()
    }

    #[test]
    fn classifica_os_tres_cadastros() {
        let found = classify(&[
            entity(1, "Mix", Some("MIX")),
            entity(2, "Tipo de Mix", None),
            entity(3, "Itens do Mix", Some("MIXITEM")),
        ])
        .unwrap();
        assert_eq!(found.types, EntityRef::Id(2));
        assert_eq!(found.mixes, EntityRef::alt("MIX"));
        assert_eq!(found.items, EntityRef::alt("MIXITEM"));
    }

    #[test]
    fn erro_claro_quando_nao_configurado() {
        let err = classify(&[]).unwrap_err().to_string();
        assert!(err.contains("Mix não configurado"), "{err}");
    }
}
