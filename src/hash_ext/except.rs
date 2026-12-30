use std::collections::HashMap;

/// All entries except given keys.
pub fn except<K, V>(map: &HashMap<K, V>, keys: &[K]) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    let mut out = map.clone();
    for k in keys {
        out.remove(k);
    }
    out
}
