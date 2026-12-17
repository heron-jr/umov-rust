//! Percent-encoding idêntico ao `encodeURIComponent` do JavaScript.
//!
//! A API exige espaço → `%20` e `:` → `%3A` (um encoder de formulário usaria `+`).

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// Caracteres que o `encodeURIComponent` NÃO escapa: `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

pub(crate) fn encode_component(value: &str) -> String {
    utf8_percent_encode(value, COMPONENT).to_string()
}

/// Recusa caminhos com um segmento `.` ou `..`.
///
/// O `encodeURIComponent` não escapa o ponto, e o padrão de URLs trata `..` como "sobe um
/// nível" (e `%2e%2e` também, então escapar não resolveria). Um altId `..` vindo de fora
/// mudaria a rota chamada: `PATCH agents/alt-id/..` viraria `PATCH agents/`. Como todas as
/// rotas passam pelos dois transportes, a checagem fica lá, num lugar só.
pub(crate) fn ensure_no_dot_segments(path: &str) -> crate::Result<()> {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    if path.split('/').any(|segment| segment == "." || segment == "..") {
        return Err(crate::Error::InvalidInput(format!(
            "`.` e `..` não podem ser usados como id ou altId: mudariam a rota chamada ({path})"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{encode_component, ensure_no_dot_segments};

    #[test]
    fn igual_ao_encode_uri_component() {
        assert_eq!(encode_component("2026-10-14 00:00:00"), "2026-10-14%2000%3A00%3A00");
        assert_eq!(encode_component("a&b=c/d?"), "a%26b%3Dc%2Fd%3F");
        assert_eq!(encode_component("-_.!~*'()"), "-_.!~*'()");
        assert_eq!(encode_component("ação"), "a%C3%A7%C3%A3o");
    }

    #[test]
    fn recusa_segmentos_de_ponto() {
        for ruim in ["agents/alt-id/..", "agents/alt-id/.", "scheduleItem/schedule/../item/x.xml", "../agents"] {
            assert!(ensure_no_dot_segments(ruim).is_err(), "{ruim}");
        }
        // `...xml` (altId `..` na v1, que vira `alternativeIdentifier/...xml`) não sobe nível.
        for ok in ["agents/alt-id/a.b", "agent/alternativeIdentifier/...xml", "agent/12.xml", "x?q=.."] {
            assert!(ensure_no_dot_segments(ok).is_ok(), "{ok}");
        }
    }
}
