use serde_json::Value;

use super::collect_query_parts::collect_query_parts;

/// Convert a JSON value into a sorted URL query string with an optional namespace.
pub fn to_query_with_namespace(value: &Value, namespace: Option<&str>) -> String {
    let mut parts = Vec::new();
    collect_query_parts(value, namespace, &mut parts);
    if !namespace.is_some_and(|n| n.contains("[]")) {
        parts.sort();
    }
    parts.join("&")
}
