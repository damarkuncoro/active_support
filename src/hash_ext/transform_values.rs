use std::collections::HashMap;
use std::hash::Hash;

/// Return a new map with all values transformed by `f`.
///
/// Mirrors `Hash#transform_values` from Ruby/ActiveSupport.
pub fn transform_values<K, V, V2, F>(map: &HashMap<K, V>, f: F) -> HashMap<K, V2>
where
    K: Clone + Eq + Hash,
    F: Fn(&V) -> V2,
{
    map.iter().map(|(k, v)| (k.clone(), f(v))).collect()
}
