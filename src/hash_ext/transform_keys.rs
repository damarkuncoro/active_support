use std::collections::HashMap;
use std::hash::Hash;

/// Return a new map with all keys transformed by `f`.
///
/// Mirrors `Hash#transform_keys` from Ruby/ActiveSupport.
pub fn transform_keys<K, K2, V, F>(map: &HashMap<K, V>, f: F) -> HashMap<K2, V>
where
    K2: Eq + Hash,
    V: Clone,
    F: Fn(&K) -> K2,
{
    map.iter().map(|(k, v)| (f(k), v.clone())).collect()
}
