use super::merge;
use std::collections::HashMap;

/// Merge two maps with `map` taking priority over `other`.
pub fn reverse_merge<K, V>(map: &HashMap<K, V>, other: &HashMap<K, V>) -> HashMap<K, V>
where
    K: Clone + Eq + std::hash::Hash,
    V: Clone,
{
    merge(other, map)
}
