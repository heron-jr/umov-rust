//! Formatos de data da API.
//!
//! A v1 usa `YYYY-MM-DD HH:MM:SS` em filtros e `YYYY-MM-DD` em datas; a v2 usa `yyyy-MM-dd` e,
//! em alguns campos, `yyyy-MM-dd HH:mm:ss` (ISO com `T` é rejeitado). Usamos os tipos "civis"
//! do [`jiff`] (sem fuso), que é exatamente o que a API espera: data/hora local do ambiente.

use jiff::civil::{Date, DateTime};

const DATE_TIME: &str = "%Y-%m-%d %H:%M:%S";

/// `2026-08-01`
///
/// ```
/// use umov::jiff::civil::date;
///
/// assert_eq!(umov::format_date(date(2026, 8, 1)), "2026-08-01");
/// ```
pub fn format_date(date: Date) -> String {
    date.to_string()
}

/// `2026-08-01 09:30:00` (com espaço, não `T`: a API rejeita o formato ISO).
///
/// ```
/// use umov::jiff::civil::date;
///
/// assert_eq!(umov::format_date_time(date(2026, 8, 1).at(9, 30, 0, 0)), "2026-08-01 09:30:00");
/// ```
pub fn format_date_time(dt: DateTime) -> String {
    dt.strftime(DATE_TIME).to_string()
}

/// Para `#[serde(serialize_with = "...")]` em campos `Option<DateTime>`.
pub(crate) fn serialize_opt_date_time<S: serde::Serializer>(
    value: &Option<DateTime>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(dt) => serializer.collect_str(&dt.strftime(DATE_TIME)),
        None => serializer.serialize_none(),
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn formata_no_padrao_da_api() {
        let d = date(2026, 8, 1);
        assert_eq!(format_date(d), "2026-08-01");
        assert_eq!(format_date_time(d.at(9, 5, 0, 0)), "2026-08-01 09:05:00");
    }

    #[test]
    fn serializa_date_no_formato_da_api() {
        // Campos `Date` usam o serde padrão do jiff: precisa continuar `YYYY-MM-DD`.
        assert_eq!(serde_json::to_value(date(2026, 1, 5)).unwrap(), "2026-01-05");
    }
}
