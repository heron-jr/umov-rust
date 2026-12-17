//! Importação/exportação de arquivos.

use std::sync::Arc;

use futures_util::stream::BoxStream;

use super::ReadOnlySimple;
use crate::util::encode::encode_component;
use crate::v1::envelope::{ListPage, ListStub, parse_list_response};
use crate::v1::transport::Transport;
use crate::v1::types::{SimpleEntity, SimpleEntityFilters};
use crate::{EntityRef, Error, Result};

/// `POST importfiles.xml`
#[derive(Debug, Clone)]
pub struct ImportFiles(pub(crate) Arc<Transport>);

impl ImportFiles {
    /// Agenda arquivos JÁ PRESENTES no FTP do cliente para importação.
    /// Vários nomes numa chamada formam um único pacote processado em sequência.
    ///
    /// # Errors
    ///
    /// - Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    /// - [`Error::InvalidInput`](crate::Error::InvalidInput) se `file_names` estiver vazio.
    pub async fn schedule<S: AsRef<str>>(&self, file_names: &[S]) -> Result<()> {
        if file_names.is_empty() {
            return Err(Error::InvalidInput("informe ao menos um arquivo para importar".into()));
        }
        // O corpo usa o ATRIBUTO `name` — montado à mão, com escape de atributo XML.
        let entries: String = file_names
            .iter()
            .map(|name| format!(r#"<entry name="{}"/>"#, quick_xml::escape::escape(name.as_ref())))
            .collect();
        self.0.post("importfiles.xml", &format!("<import><files>{entries}</files></import>")).await?;
        Ok(())
    }
}

/// Layouts de importação (somente leitura).
#[derive(Debug, Clone)]
pub struct ImportLayouts(pub(crate) ReadOnlySimple);

impl ImportLayouts {
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn list(&self, filters: &SimpleEntityFilters) -> Result<ListPage> {
        self.0.list(filters).await
    }

    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn get(&self, r: impl Into<EntityRef>) -> Result<SimpleEntity> {
        self.0.get(r).await
    }

    pub fn stream(&self, filters: SimpleEntityFilters) -> BoxStream<'static, Result<ListStub>> {
        self.0.stream(filters)
    }

    /// Layouts de importação de uma entidade específica (ex.: `item`).
    ///
    /// # Errors
    ///
    /// Os [erros comuns](crate::Error#erros-comuns) das chamadas à API v1.
    pub async fn by_entity(&self, entity: &str) -> Result<ListPage> {
        let path = format!("importLayout/entity/{}.xml", encode_component(entity));
        parse_list_response(&self.0.transport.get(&path, &Vec::new()).await?)
    }
}
