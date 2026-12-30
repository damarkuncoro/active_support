use serde_json::{Map, Value};

/// Recursively transform all object keys in a JSON value using `f`.
pub fn deep_transform_keys<F>(v: &Value, f: &F) -> Value
where
    F: Fn(&str) -> String + ?Sized,
{
    match v {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                out.insert(f(k), deep_transform_keys(val, f));
            }
            Value::Object(out)
        }
        Value::Array(arr) => {
            Value::Array(arr.iter().map(|x| deep_transform_keys(x, f)).collect())
        }
        _ => v.clone(),
    }
}
