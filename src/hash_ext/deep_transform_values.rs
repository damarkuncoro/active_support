use serde_json::{Map, Value};

/// Recursively transform all leaf (non-object, non-array) values in a JSON value using `f`.
pub fn deep_transform_values<F>(v: &Value, f: &F) -> Value
where
    F: Fn(&Value) -> Value + ?Sized,
{
    match v {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                out.insert(k.clone(), deep_transform_values(val, f));
            }
            Value::Object(out)
        }
        Value::Array(arr) => {
            Value::Array(arr.iter().map(|x| deep_transform_values(x, f)).collect())
        }
        _ => f(v),
    }
}
