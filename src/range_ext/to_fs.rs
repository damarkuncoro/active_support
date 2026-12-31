use std::fmt::Display;
use std::ops::Range;

/// Format a half-open range using ActiveSupport's `Range#to_fs` format names.
///
/// Supported formats: `"db"` -> `"BETWEEN '<start>' AND '<end>'"`.
pub fn to_fs_range<T: Display>(range: &Range<T>, format: &str) -> String {
    match format {
        "db" => format!("BETWEEN '{}' AND '{}'", range.start, range.end),
        _ => format!("{}..{}", range.start, range.end),
    }
}
