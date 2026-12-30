use std::collections::HashMap;

/// Convert keys to strings.
pub fn stringify_keys<K, V>(map: &HashMap<K, V>) -> HashMap<String, V>
where
    K: ToString,
    V: Clone,
{
    map.iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}
