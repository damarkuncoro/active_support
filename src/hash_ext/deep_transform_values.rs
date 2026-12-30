use super::*;

pub fn deep_transform_values(v: &Value, f: &dyn Fn(&Value) -> Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, val) in map {
                out.insert(k.clone(), super::deep_transform_values(val, f));
            }
            // apply to leaf? ActiveSupport transforms values; apply f to each value after recursion? 
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(|x| super::deep_transform_values(x, f)).collect()),
        _ => f(v),
    }
}

