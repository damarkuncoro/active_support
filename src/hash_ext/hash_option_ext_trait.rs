use std::collections::HashMap;
use crate::hash_ext::compact;

/// Compact helpers for Option-valued hashes.
pub trait HashOptionExt<V> {
    /// Remove `None` values.
    fn compact(&self) -> HashMap<String, V>;
}

impl<V: Clone> HashOptionExt<V> for HashMap<String, Option<V>> {
    fn compact(&self) -> HashMap<String, V> {
        compact(self)
    }
}
