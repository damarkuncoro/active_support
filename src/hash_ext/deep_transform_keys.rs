use super::*;

pub fn deep_transform_keys(v: &Value, f: &dyn Fn(&str) -> String) -> Value {
    match v {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, val) in map {
                out.insert(f(k), super::deep_transform_keys(val, f));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(|x| super::deep_transform_keys(x, f)).collect()),
        _ => v.clone(),
    }
}

