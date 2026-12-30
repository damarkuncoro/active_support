use std::collections::HashMap;

/// Merge with self taking priority.
pub fn reverse_merge<K, V>(map: &HashMap<K, V>, other: &HashMap<K, V>) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    let mut out = other.clone();
    for (k, v) in map {
        out.insert(k.clone(), v.clone());
    }
    out
}
