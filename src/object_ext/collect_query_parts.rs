use serde_json::Value;

use super::cgi_escape::cgi_escape;

pub(super) fn collect_query_parts(value: &Value, key: Option<&str>, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let is_empty_container = matches!(v, Value::Object(m) if m.is_empty())
                    || matches!(v, Value::Array(a) if a.is_empty());
                if is_empty_container {
                    continue;
                }
                let next_key = match key {
                    Some(ns) => format!("{}[{}]", ns, k),
                    None => k.clone(),
                };
                collect_query_parts(v, Some(&next_key), out);
            }
        }
        Value::Array(items) => {
            let prefix = format!("{}[]", key.unwrap_or(""));
            if items.is_empty() {
                out.push(cgi_escape(&prefix));
            } else {
                for item in items {
                    collect_query_parts(item, Some(&prefix), out);
                }
            }
        }
        Value::Null => {
            if let Some(k) = key {
                out.push(cgi_escape(k));
            }
        }
        Value::Bool(b) => {
            if let Some(k) = key {
                out.push(format!("{}={}", cgi_escape(k), b));
            }
        }
        Value::Number(n) => {
            if let Some(k) = key {
                out.push(format!("{}={}", cgi_escape(k), cgi_escape(&n.to_string())));
            }
        }
        Value::String(s) => {
            if let Some(k) = key {
                out.push(format!("{}={}", cgi_escape(k), cgi_escape(s)));
            }
        }
    }
}
