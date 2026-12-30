use serde_json::Value;

/// Form-URL-encode a string (space -> `+`, unreserved ASCII kept verbatim),
/// mirroring Ruby's `CGI.escape`.
fn cgi_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

/// Convert a JSON value into a sorted URL query string, mirroring
/// ActiveSupport's `Object#to_query` / `Hash#to_query`.
pub fn to_query(value: &Value) -> String {
    to_query_with_namespace(value, None)
}

/// Convert a JSON value into a sorted URL query string with an optional namespace.
pub fn to_query_with_namespace(value: &Value, namespace: Option<&str>) -> String {
    let mut parts = Vec::new();
    collect_query_parts(value, namespace, &mut parts);
    if !namespace.is_some_and(|n| n.contains("[]")) {
        parts.sort();
    }
    parts.join("&")
}

fn collect_query_parts(value: &Value, key: Option<&str>, out: &mut Vec<String>) {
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
