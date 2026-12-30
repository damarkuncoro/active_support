use super::{pluralize, underscore};

/// Convert a class name to a pluralized snake_case table name.
pub fn tableize(s: &str) -> String {
    pluralize(&underscore(s))
}
