use std::collections::HashMap;

/// Subset of given keys.
pub fn slice<K, V>(map: &HashMap<K, V>, keys: &[K]) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    let mut out = HashMap::new();
    for k in keys {
        if let Some(v) = map.get(k) {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}
