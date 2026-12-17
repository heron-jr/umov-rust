//! Auto-paginação das listagens.
//!
//! Em TS isso era um `async function*` (gerador assíncrono). Em Rust o equivalente é um
//! [`Stream`]: uma sequência assíncrona que você consome com `while let Some(x) = s.try_next().await?`.

use std::future::Future;

use futures_util::stream::{self, BoxStream, StreamExt, TryStreamExt};

use super::envelope::{ListPage, ListStub};
use crate::Result;

/// Tamanhos de página que a uMov.me permite configurar por ambiente.
const KNOWN_PAGE_SIZES: [usize; 3] = [25, 50, 100];

/// Decide se ainda há páginas depois da atual — lógica pura, sem rede.
///
/// - Com `page_size` (config do ambiente): para na primeira página com menos entradas.
/// - Sem (modo automático): página vazia encerra; tamanho fora de 25/50/100 é certamente a
///   última; página menor que a primeira também. Custo: no máximo UMA requisição extra.
#[derive(Debug)]
pub(crate) struct PageCursor {
    page_size: Option<usize>,
    first_len: Option<usize>,
}

impl PageCursor {
    pub fn new(page_size: Option<usize>) -> Self {
        Self { page_size, first_len: None }
    }

    pub fn has_more_after(&mut self, len: usize) -> bool {
        if len == 0 {
            return false;
        }
        if let Some(size) = self.page_size {
            return len >= size;
        }
        if !KNOWN_PAGE_SIZES.contains(&len) {
            return false;
        }
        match self.first_len {
            None => {
                self.first_len = Some(len);
                true
            }
            Some(first) => len >= first,
        }
    }
}

/// Gera os stubs de todas as páginas, chamando `fetch(1)`, `fetch(2)`… até a última.
pub(crate) fn paginate<F, Fut>(page_size: Option<usize>, fetch: F) -> BoxStream<'static, Result<ListStub>>
where
    F: FnMut(u32) -> Fut + Send + 'static,
    Fut: Future<Output = Result<ListPage>> + Send + 'static,
{
    // Estado: Some((próxima página, cursor, fetch)) enquanto houver páginas; None encerra.
    let initial = Some((1u32, PageCursor::new(page_size), fetch));
    stream::try_unfold(initial, |state| async move {
        let Some((page, mut cursor, mut fetch)) = state else {
            return Ok::<_, crate::Error>(None);
        };
        let entries = fetch(page).await?.entries;
        let next = cursor.has_more_after(entries.len()).then_some((page + 1, cursor, fetch));
        Ok(Some((entries, next)))
    })
    // Cada item do stream acima é uma página (Vec); achatamos em stubs individuais.
    .map_ok(|entries| stream::iter(entries.into_iter().map(Ok)))
    .try_flatten()
    .boxed()
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[test]
    fn modo_automatico() {
        let mut c = PageCursor::new(None);
        assert!(c.has_more_after(100));
        assert!(c.has_more_after(100));
        assert!(!c.has_more_after(37));

        assert!(!PageCursor::new(None).has_more_after(7), "tamanho fora de 25/50/100 é a última");
        assert!(!PageCursor::new(None).has_more_after(0));

        let mut c = PageCursor::new(None);
        assert!(c.has_more_after(50));
        assert!(!c.has_more_after(25), "página menor que a primeira é a última");
    }

    #[test]
    fn com_page_size_configurado() {
        let mut c = PageCursor::new(Some(25));
        assert!(c.has_more_after(25));
        assert!(!c.has_more_after(24));
    }

    fn page(range: std::ops::Range<i64>) -> ListPage {
        let entries: Vec<_> = range.map(|id| ListStub { id, link: String::new() }).collect();
        ListPage { size: entries.len(), entries }
    }

    #[tokio::test]
    async fn percorre_paginas_ate_a_ultima() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let log = calls.clone();
        let ids: Vec<i64> = paginate(None, move |p| {
            log.lock().unwrap().push(p);
            async move {
                Ok(match p {
                    1 => page(0..25),
                    2 => page(25..50),
                    _ => page(50..60),
                })
            }
        })
        .map_ok(|s| s.id)
        .try_collect()
        .await
        .unwrap();
        assert_eq!(ids, (0..60).collect::<Vec<_>>());
        assert_eq!(*calls.lock().unwrap(), vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn propaga_erro_da_pagina() {
        let result: Result<Vec<ListStub>> =
            paginate(None, |_| async { Err(crate::Error::Config("x".into())) }).try_collect().await;
        assert!(result.is_err());
    }
}
