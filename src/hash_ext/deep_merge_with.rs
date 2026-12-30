use serde_json::{Map, Value};

/// Recursively merge two JSON objects using `resolver` on non-object key conflicts.
///
/// Mirrors `Hash#deep_merge` with a block from ActiveSupport.
pub fn deep_merge_with<F>(a: &Value, b: &Value, resolver: &F) -> Value
where
    F: Fn(&str, &Value, &Value) -> Value,
{
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            let mut out: Map<String, Value> = ma.clone();
            for (k, vb) in mb {
                let merged = match out.get(k) {
                    Some(va) => match (va, vb) {
                        (Value::Object(_), Value::Object(_)) => deep_merge_with(va, vb, resolver),
                        _ => resolver(k, va, vb),
                    },
                    None => vb.clone(),
                };
                out.insert(k.clone(), merged);
            }
            Value::Object(out)
        }
        _ => b.clone(),
    }
}
