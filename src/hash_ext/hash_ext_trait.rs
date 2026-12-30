use std::collections::HashMap;
use crate::hash_ext::{assert_valid_keys, except, merge, reverse_merge, slice, stringify_keys};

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
