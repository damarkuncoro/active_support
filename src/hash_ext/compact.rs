use std::collections::HashMap;

/// Remove `None` values from an `Option`-valued map.
pub fn compact<K, V>(map: &HashMap<K, Option<V>>) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    map.iter()
        .filter_map(|(k, v)| v.as_ref().map(|x| (k.clone(), x.clone())))
        .collect()
}
