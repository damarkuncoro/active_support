use serde_json::Value;

use super::to_query_with_namespace::to_query_with_namespace;

/// Convert a JSON value into a sorted URL query string, mirroring
/// ActiveSupport's `Object#to_query` / `Hash#to_query`.
pub fn to_query(value: &Value) -> String {
    to_query_with_namespace(value, None)
}
