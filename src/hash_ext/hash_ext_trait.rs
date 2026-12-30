use crate::blank::Blank;
use crate::hash_ext::{
    assert_valid_keys, compact_blank, except, merge, reverse_merge, slice, stringify_keys,
    transform_keys, transform_values,
};
use std::collections::HashMap;

/// Hash core extensions from ActiveSupport.
pub trait HashExt<K, V> {
    /// Merge with self taking priority.
    fn reverse_merge(&self, other: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone;
    /// Alias of `reverse_merge`, matching `Hash#with_defaults`.
    fn with_defaults(&self, defaults: &HashMap<K, V>) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Clone,
    {
        self.reverse_merge(defaults)
    }
    /// Remove entries whose values are blank.
    fn compact_blank(&self) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Blank + Clone;
    /// Transform all keys using `f`.
    fn transform_keys<K2, F>(&self, f: F) -> HashMap<K2, V>
    where
        K2: Eq + std::hash::Hash,
        V: Clone,
        F: Fn(&K) -> K2;
    /// Transform all values using `f`.
    fn transform_values<V2, F>(&self, f: F) -> HashMap<K, V2>
    where
        K: Clone + Eq + std::hash::Hash,
        F: Fn(&V) -> V2;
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
    fn compact_blank(&self) -> HashMap<K, V>
    where
        K: Clone + Eq + std::hash::Hash,
        V: Blank + Clone,
    {
        compact_blank(self)
    }
    fn transform_keys<K2, F>(&self, f: F) -> HashMap<K2, V>
    where
        K2: Eq + std::hash::Hash,
        V: Clone,
        F: Fn(&K) -> K2,
    {
        transform_keys(self, f)
    }
    fn transform_values<V2, F>(&self, f: F) -> HashMap<K, V2>
    where
        K: Clone + Eq + std::hash::Hash,
        F: Fn(&V) -> V2,
    {
        transform_values(self, f)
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
