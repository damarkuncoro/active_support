use std::collections::HashMap;

/// Remove None values from an Option-valued map.
pub fn compact<V: Clone>(map: &HashMap<String, Option<V>>) -> HashMap<String, V> {
    map.iter()
        .filter_map(|(k, v)| v.as_ref().map(|x| (k.clone(), x.clone())))
        .collect::<HashMap<String, V>>()
}
