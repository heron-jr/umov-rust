//! O recurso genérico da v1.
//!
//! `Resource<D, C, U, F>` é parametrizado por quatro tipos:
//! - `D` — o **detalhe** devolvido por `get` (ex.: [`Agent`](super::types::Agent));
//! - `C` — o payload de **criação** (ex.: [`AgentCreate`](super::types::AgentCreate));
//! - `U` — o payload de **atualização** parcial;
//! - `F` — os **filtros** da listagem.
//!
//! `create`/`update` só existem quando `C`/`U` implementam `Serialize`. Recursos somente leitura
//! usam [`NoWrite`] (um tipo impossível de construir), então chamar `create` neles nem compila.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use futures_util::stream::{BoxStream, StreamExt, TryStreamExt};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::envelope::{ListPage, ListStub, parse_detail_response, parse_list_response, parse_write_response};
use super::pagination::paginate;
use super::transport::{PageSize, Query, Transport};
use super::xml::serialize_entity;
use crate::{EntityRef, Error, Result};

/// Documento sem schema fixo (shapes que a uMov.me não documenta).
pub type Document = Map<String, Value>;

/// Marca uma operação que a API não oferece para o recurso. Não tem valores possíveis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoWrite {}

/// Quantos detalhes `stream_hydrated` busca adiantado. A concorrência real é governada pelo
/// rate limiter do cliente.
const HYDRATE_PREFETCH: usize = 4;

/// Recurso CRUD da API v1. Barato de clonar (só contadores de referência).
pub struct Resource<D, C, U, F> {
    pub(crate) transport: Arc<Transport>,
    /// Path sem `.xml` (ex.: `agent`, `customEntity/12/customEntityEntry`).
    pub(crate) path: Arc<str>,
    /// Elemento raiz do XML do detalhe e dos payloads (ex.: `agent`).
    pub(crate) root: Arc<str>,
    /// Entidade "dona" em recursos aninhados (custom fields, entries de custom entity).
    pub(crate) parent: Option<EntityRef>,
    // `PhantomData` diz ao compilador que usamos D/C/U/F sem guardar valores deles.
    // A forma `fn() -> ...` mantém o recurso Send + Sync independentemente desses tipos.
    _types: TypeMarker<D, C, U, F>,
}

type TypeMarker<D, C, U, F> = PhantomData<fn() -> (D, C, U, F)>;

// `#[derive(Clone)]` exigiria `D: Clone` etc. sem necessidade; implementamos à mão.
impl<D, C, U, F> Clone for Resource<D, C, U, F> {
    fn clone(&self) -> Self {
        Self {
            transport: Arc::clone(&self.transport),
            path: Arc::clone(&self.path),
            root: Arc::clone(&self.root),
            parent: self.parent.clone(),
            _types: PhantomData,
        }
    }
}

impl<D, C, U, F> fmt::Debug for Resource<D, C, U, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Resource").field("path", &self.path).field("root", &self.root).finish()
    }
}

impl<D, C, U, F> Resource<D, C, U, F> {
    /// Recurso cujo elemento raiz é igual ao path (o caso comum).
    pub(crate) fn new(transport: &Arc<Transport>, path: &str) -> Self {
        Self::with_root(transport, path, path)
    }

    pub(crate) fn with_root(transport: &Arc<Transport>, path: &str, root: &str) -> Self {
        Self {
            transport: Arc::clone(transport),
            path: path.into(),
            root: root.into(),
            parent: None,
            _types: PhantomData,
        }
    }

    pub(crate) fn with_parent(mut self, parent: EntityRef) -> Self {
        self.parent = Some(parent);
        self
    }

    /// `{path}/{ref}.xml`
    pub(crate) fn item_path(&self, r: &EntityRef) -> String {
        format!("{}/{}.xml", self.path, r.v1_path())
    }

    /// POST de atualização com qualquer payload serializável (usado também por operações
    /// específicas, como `activity_histories().set_approval`).
    pub(crate) async fn post_update<P: Serialize + ?Sized>(&self, r: &EntityRef, payload: &P) -> Result<()> {
        let xml = serialize_entity(&self.root, payload)?;
        parse_write_response(&self.transport.post(&self.item_path(r), &xml).await?)?;
        Ok(())
    }
}

/// Leitura: disponível em todo recurso.
impl<D, C, U, F> Resource<D, C, U, F>
where
    D: DeserializeOwned + Send + 'static,
    C: 'static,
    U: 'static,
    F: Serialize + Send + Sync + 'static,
{
    /// Primeira página da listagem. A lista traz só stubs (`id` + `link`); use [`get`](Self::get)
    /// ou [`stream_hydrated`](Self::stream_hydrated) para os detalhes.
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
    /// let pagina = umov.agents().list(&AgentFilters { active: Some(true), ..Default::default() }).await?;
    /// for stub in &pagina.entries {
    ///     println!("agente {}", stub.id); // só id + link; o detalhe vem do `get`
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list(&self, filters: &F) -> Result<ListPage> {
        self.fetch_page(filters, None).await
    }

    /// Uma página específica (começa em 1).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn list_page(&self, filters: &F, page: u32) -> Result<ListPage> {
        self.fetch_page(filters, Some(page)).await
    }

    /// Existe algum registro que case com os filtros? Faz UMA requisição.
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn exists(&self, filters: &F) -> Result<bool> {
        Ok(!self.list(filters).await?.entries.is_empty())
    }

    /// Detalhe por id interno (`get(42)`) ou alternativeIdentifier (`get("OS-1")`).
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - Um id/altId inexistente vira [`Error::Api`](crate::Error::Api) com [`Error::is_not_found`](crate::Error::is_not_found) verdadeiro.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use umov::prelude::*;
    /// # async fn exemplo(umov: UmovClient) -> umov::Result<()> {
    /// let por_alt_id = umov.agents().get("TEC-042").await?; // texto = alternativeIdentifier
    /// let por_id = umov.agents().get(1234).await?;          // número = id interno
    /// println!("{} / {}", por_alt_id.name, por_id.name);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(&self, r: impl Into<EntityRef>) -> Result<D> {
        let xml = self.transport.get(&self.item_path(&r.into()), &Query::new()).await?;
        parse_detail_response(&xml, &self.root)
    }

    /// Todos os stubs, página por página, até a última (auto-paginação).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use umov::prelude::*;
    /// # async fn exemplo(umov: UmovClient) -> umov::Result<()> {
    /// // Só os ids, de todas as páginas — barato (uma requisição por página).
    /// let ids: Vec<i64> = umov.service_locals().stream(Default::default()).map_ok(|s| s.id).try_collect().await?;
    /// println!("{} locais", ids.len());
    /// # Ok(())
    /// # }
    /// ```
    pub fn stream(&self, filters: F) -> BoxStream<'static, Result<ListStub>> {
        let this = self.clone();
        let filters = Arc::new(filters);
        paginate(self.transport.page_size.map(PageSize::get), move |page| {
            let this = this.clone();
            let filters = Arc::clone(&filters);
            async move { this.fetch_page(&filters, Some(page)).await }
        })
    }

    /// Todos os registros já com o detalhe completo — resolve o N+1 da API buscando os detalhes
    /// com uma pequena janela de prefetch, na ordem da listagem.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use umov::prelude::*;
    /// # async fn exemplo(umov: UmovClient) -> umov::Result<()> {
    /// let filtros = ScheduleFilters { situation: Some(50), ..Default::default() };
    /// // `take(10)` para de buscar depois de 10: o que ainda não saiu é cancelado.
    /// let mut tarefas = umov.schedules().stream_hydrated(filtros).take(10);
    /// while let Some(tarefa) = tarefas.try_next().await? {
    ///     println!("{} {:?}", tarefa.id, tarefa.date);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn stream_hydrated(&self, filters: F) -> BoxStream<'static, Result<D>> {
        let this = self.clone();
        self.stream(filters)
            .map_ok(move |stub| {
                let this = this.clone();
                async move { this.get(stub.id).await }
            })
            .try_buffered(HYDRATE_PREFETCH)
            .boxed()
    }

    async fn fetch_page(&self, filters: &F, page: Option<u32>) -> Result<ListPage> {
        let mut query = filters_to_query(filters)?;
        if let Some(page) = page {
            query.push(("paging.page".into(), page.to_string()));
        }
        parse_list_response(&self.transport.get(&format!("{}.xml", self.path), &query).await?)
    }
}

/// Criação: só quando `C` é um payload de verdade.
impl<D, C: Serialize, U, F> Resource<D, C, U, F> {
    /// Cria o registro e devolve o id interno.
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
    /// let mut novo = ServiceLocalCreate::new("Loja Centro");
    /// novo.alternative_identifier = Some("LOJA-001".into());
    /// let id = umov.service_locals().create(&novo).await?;
    /// println!("criado com id {id}");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create(&self, payload: &C) -> Result<i64> {
        let xml = serialize_entity(&self.root, payload)?;
        let res = parse_write_response(&self.transport.post(&format!("{}.xml", self.path), &xml).await?)?;
        res.id.ok_or_else(|| Error::UnexpectedResponse(format!("create de {} respondeu sem <resourceId>", self.path)))
    }
}

/// Atualização parcial: só quando `U` é um payload de verdade.
impl<D, C, U: Serialize, F> Resource<D, C, U, F> {
    /// Atualiza só os campos presentes no payload (os `None` não são enviados).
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
    /// // Só `active` é enviado; os demais campos (None) ficam como estão na uMov.me.
    /// let parcial = AgentUpdate { active: Some(false), ..Default::default() };
    /// umov.agents().update("TEC-042", &parcial).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn update(&self, r: impl Into<EntityRef>, payload: &U) -> Result<()> {
        self.post_update(&r.into(), payload).await
    }
}

/// Filtros tipados → query string. Campos `None` são omitidos; o mapa `raw` (achatado na struct)
/// passa parâmetros arbitrários, como filtros por custom field.
pub(crate) fn filters_to_query<F: Serialize + ?Sized>(filters: &F) -> Result<Query> {
    let invalid = |msg: String| Error::InvalidInput(format!("filtros: {msg}"));
    let map = match serde_json::to_value(filters).map_err(|e| invalid(e.to_string()))? {
        Value::Null => return Ok(Query::new()),
        Value::Object(map) => map,
        other => return Err(invalid(format!("esperava uma struct, recebi {other}"))),
    };
    let mut query = Query::new();
    for (key, value) in map {
        let text = match value {
            Value::Null => continue,
            Value::String(s) => s,
            Value::Bool(_) | Value::Number(_) => value.to_string(),
            other => return Err(invalid(format!("'{key}' precisa ser um valor simples, recebi {other}"))),
        };
        query.push((key, text));
    }
    Ok(query)
}

// ---------------------------------------------------------------------------------------------
// Lote (batch) e delete — reaproveitados pelos recursos específicos.
// ---------------------------------------------------------------------------------------------

/// Configuração de `POST /batch/{path}.xml`.
pub(crate) struct BatchSpec<'a> {
    pub path: &'a str,
    /// Elemento raiz do lote (ex.: `schedules`).
    pub wrapper: &'a str,
    /// Elemento de cada item (ex.: `schedule`).
    pub item_root: &'a str,
    /// Máximo por lote (100; tarefas 50).
    pub max: usize,
}

/// Batch da uMov.me: upsert por alternativeIdentifier, ATÔMICO — qualquer erro aborta o lote.
/// Com `chunked`, divide em lotes de `max` enviados em sequência (cada um atômico à parte).
pub(crate) async fn upsert_batch<T: Serialize>(
    transport: &Transport,
    spec: BatchSpec<'_>,
    items: &[T],
    chunked: bool,
) -> Result<Vec<ListStub>> {
    if items.len() > spec.max && !chunked {
        return Err(Error::InvalidInput(format!(
            "batch de {} aceita no máximo {} itens por chamada (recebeu {}). Use a variante `_chunked` \
             para dividir — mas cada lote passa a ser atômico separadamente",
            spec.path,
            spec.max,
            items.len()
        )));
    }
    let mut stubs = Vec::with_capacity(items.len());
    for chunk in items.chunks(spec.max) {
        let list = serde_json::to_value(chunk).map_err(|e| Error::InvalidInput(e.to_string()))?;
        let body = Value::Object(Map::from_iter([(spec.item_root.to_owned(), list)]));
        let xml = serialize_entity(spec.wrapper, &body)?;
        let page = parse_list_response(&transport.post(&format!("batch/{}.xml", spec.path), &xml).await?)?;
        stubs.extend(page.entries);
    }
    Ok(stubs)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Serialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct Filtros {
        #[serde(skip_serializing_if = "Option::is_none")]
        situation: Option<i64>,
        #[serde(rename = "agent.active", skip_serializing_if = "Option::is_none")]
        agent_active: Option<bool>,
        #[serde(flatten)]
        raw: BTreeMap<String, String>,
    }

    #[test]
    fn filtros_viram_query() {
        let f = Filtros {
            situation: Some(50),
            agent_active: Some(true),
            raw: BTreeMap::from([("regiao".to_owned(), "sul".to_owned())]),
        };
        assert_eq!(
            filters_to_query(&f).unwrap(),
            vec![
                ("situation".to_owned(), "50".to_owned()),
                ("agent.active".to_owned(), "true".to_owned()),
                ("regiao".to_owned(), "sul".to_owned()),
            ]
        );
        assert!(filters_to_query(&Filtros::default()).unwrap().is_empty());
    }
}
