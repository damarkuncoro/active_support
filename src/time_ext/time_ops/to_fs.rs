use chrono::{DateTime, Datelike, Utc};
use crate::inflections::ordinalize;

/// Data-driven named strftime formats matching ActiveSupport `to_fs`.
const TIME_FORMATS: &[(&str, &str)] = &[
    ("db", "%Y-%m-%d %H:%M:%S"),
    ("number", "%Y%m%d%H%M%S"),
    ("nsec", "%Y-%m-%d %H:%M:%S.%9f"),
    ("httpdate", "%a, %d %b %Y %H:%M:%S GMT"),
    ("long", "%B %d, %Y %H:%M"),
    ("short", "%d %b %H:%M"),
];

/// Format a UTC timestamp using a named ActiveSupport format.
pub(crate) fn to_fs(dt: DateTime<Utc>, format: &str) -> String {
    if format == "long_ordinal" {
        let month = dt.format("%B");
        let day_ord = ordinalize(&dt.day().to_string());
        let rest = dt.format("%Y %H:%M");
        return format!("{} {}, {}", month, day_ord, rest);
    }
    if let Some(&(_, pattern)) = TIME_FORMATS.iter().find(|&&(name, _)| name == format) {
        return dt.format(pattern).to_string();
    }
    dt.to_rfc3339()
}
