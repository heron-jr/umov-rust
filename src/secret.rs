//! Valores sensíveis (senhas) que não podem aparecer em logs.

use std::fmt;

use serde::Serialize;

/// Uma senha ou outro valor sensível: vai normalmente para a API, mas o `Debug` mostra `***`.
///
/// Assim um `tracing::debug!(?payload)` ou um `println!("{payload:?}")` não vaza a senha.
/// Não implementa `Display` de propósito; para ler o valor, use [`Secret::expose`].
///
/// ```
/// use umov::Secret;
///
/// let senha = Secret::from("s3nh@");
/// assert_eq!(format!("{senha:?}"), "***");
/// assert_eq!(senha.expose(), "s3nh@");
/// ```
#[derive(Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// Embrulha o valor.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// O valor em texto puro. Cuidado ao registrar em log.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for Secret {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::Secret;

    #[test]
    fn serializa_o_valor_mas_esconde_no_debug() {
        let s = Secret::from("segredo");
        assert_eq!(serde_json::to_value(&s).unwrap(), "segredo");
        assert_eq!(format!("{s:?}"), "***");
        assert_eq!(format!("{:?}", Some(s)), "Some(***)");
    }
}
