use std::collections::HashMap;
use std::hash::Hash;

use crate::blank::Blank;

/// Return a new map with all entries whose values are blank removed.
///
/// Mirrors `Hash#compact_blank` from ActiveSupport.
pub fn compact_blank<K, V>(map: &HashMap<K, V>) -> HashMap<K, V>
where
    K: Clone + Eq + Hash,
    V: Blank + Clone,
{
    map.iter()
        .filter(|(_, v)| v.is_present())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}
