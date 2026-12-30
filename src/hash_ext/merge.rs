use std::collections::HashMap;

/// Merge, other taking priority.
pub fn merge<K, V>(map: &HashMap<K, V>, other: &HashMap<K, V>) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    let mut out = map.clone();
    for (k, v) in other {
        out.insert(k.clone(), v.clone());
    }
    out
}
