use std::collections::HashMap;

use crate::blank::Blank;

/// Insertion-ordered options map mirroring Rails' `ActiveSupport::OrderedOptions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderedOptions<V> {
    order: Vec<String>,
    values: HashMap<String, V>,
}

impl<V> Default for OrderedOptions<V> {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            values: HashMap::new(),
        }
    }
}

impl<V> OrderedOptions<V> {
    /// Create an empty `OrderedOptions`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a key to `value`, preserving initial insertion order.
    pub fn set(&mut self, key: impl Into<String>, value: V) -> Option<V> {
        let k = key.into();
        if !self.values.contains_key(&k) {
            self.order.push(k.clone());
        }
        self.values.insert(k, value)
    }

    /// Get a reference to the value for `key`.
    pub fn get(&self, key: impl AsRef<str>) -> Option<&V> {
        self.values.get(key.as_ref())
    }

    /// Remove a key and its value.
    pub fn remove(&mut self, key: impl AsRef<str>) -> Option<V> {
        let k = key.as_ref();
        let removed = self.values.remove(k);
        if removed.is_some() {
            self.order.retain(|existing| existing != k);
        }
        removed
    }

    /// Return keys in insertion order.
    pub fn keys(&self) -> &[String] {
        &self.order
    }

    /// Iterate over `(&str, &V)` pairs in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.order
            .iter()
            .filter_map(|k| self.values.get(k).map(|v| (k.as_str(), v)))
    }

    /// Number of stored options.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return `true` if no options are set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Return `true` if `key` is set.
    pub fn contains_key(&self, key: impl AsRef<str>) -> bool {
        self.values.contains_key(key.as_ref())
    }
}

impl<V> Blank for OrderedOptions<V> {
    fn is_blank(&self) -> bool {
        self.values.is_empty()
    }
}
