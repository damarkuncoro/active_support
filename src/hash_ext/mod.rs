//! Hash core extensions from ActiveSupport.

use std::collections::HashMap;
pub use serde_json::Value;

mod reverse_merge;
mod slice;
mod except;
mod assert_valid_keys;
mod stringify_keys;
mod merge;
mod compact;
mod deep_merge;
mod deep_transform_keys;
mod deep_transform_values;

pub use reverse_merge::reverse_merge;
pub use slice::slice;
pub use except::except;
pub use assert_valid_keys::assert_valid_keys;
pub use stringify_keys::stringify_keys;
pub use merge::merge;
pub use compact::compact;
pub use deep_merge::deep_merge;
pub use deep_transform_keys::deep_transform_keys;
pub use deep_transform_values::deep_transform_values;

/// Hash core extensions from ActiveSupport.
pub trait HashExt<K, V> {
    /// Merge with self taking priority.
    fn reverse_merge(&self, other: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone;
    /// Subset of given keys.
    fn slice(&self, keys: &[K]) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone;
    /// All entries except given keys.
    fn except(&self, keys: &[K]) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone;
    /// Validate keys against a list.
    fn assert_valid_keys(&self, valid: &[K]) -> Result<(), String>
    where
        K: PartialEq + std::fmt::Display;
    /// Convert keys to strings.
    fn stringify_keys(&self) -> HashMap<String, V>
    where
        K: ToString,
        V: Clone;
    /// Merge, other taking priority.
    fn merge(&self, other: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone;
}

impl<K, V> HashExt<K, V> for HashMap<K, V> {
    fn reverse_merge(&self, other: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone,
    {
        reverse_merge(self, other)
    }
    fn slice(&self, keys: &[K]) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone,
    {
        slice(self, keys)
    }
    fn except(&self, keys: &[K]) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone,
    {
        except(self, keys)
    }
    fn assert_valid_keys(&self, valid: &[K]) -> Result<(), String>
    where
        K: PartialEq + std::fmt::Display,
    {
        assert_valid_keys(self, valid)
    }
    fn stringify_keys(&self) -> HashMap<String, V>
    where
        K: ToString,
        V: Clone,
    {
        stringify_keys(self)
    }
    fn merge(&self, other: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone,
    {
        merge(self, other)
    }
}

/// Compact helpers for Option-valued hashes.
pub trait HashOptionExt<V> {
    /// Remove None values.
    fn compact(&self) -> HashMap<String, V>;
}

impl<V: Clone> HashOptionExt<V> for HashMap<String, Option<V>> {
    fn compact(&self) -> HashMap<String, V> {
        compact(self)
    }
}
