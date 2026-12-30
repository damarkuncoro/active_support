use std::collections::HashMap;
use std::ops::Deref;

use crate::blank::Blank;

/// A string-keyed map accepting any `AsRef<str>` key for lookups and mutations,
/// mirroring Rails' `ActiveSupport::HashWithIndifferentAccess`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashWithIndifferentAccess<V> {
    inner: HashMap<String, V>,
}

impl<V> Default for HashWithIndifferentAccess<V> {
    fn default() -> Self {
        Self {
            inner: HashMap::new(),
        }
    }
}

impl<V> HashWithIndifferentAccess<V> {
    /// Create an empty map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a key-value pair, converting the key to `String`.
    pub fn insert(&mut self, key: impl Into<String>, value: V) -> Option<V> {
        self.inner.insert(key.into(), value)
    }

    /// Get a reference to the value associated with `key`.
    pub fn get(&self, key: impl AsRef<str>) -> Option<&V> {
        self.inner.get(key.as_ref())
    }

    /// Get a mutable reference to the value associated with `key`.
    pub fn get_mut(&mut self, key: impl AsRef<str>) -> Option<&mut V> {
        self.inner.get_mut(key.as_ref())
    }

    /// Return `true` if `key` is present.
    pub fn contains_key(&self, key: impl AsRef<str>) -> bool {
        self.inner.contains_key(key.as_ref())
    }

    /// Remove and return the value associated with `key`.
    pub fn remove(&mut self, key: impl AsRef<str>) -> Option<V> {
        self.inner.remove(key.as_ref())
    }

    /// Return a new map containing only the specified keys.
    pub fn slice(&self, keys: &[&str]) -> Self
    where
        V: Clone,
    {
        let mut out = HashMap::new();
        for key in keys {
            if let Some(val) = self.inner.get(*key) {
                out.insert((*key).to_string(), val.clone());
            }
        }
        Self { inner: out }
    }

    /// Return a new map excluding the specified keys.
    pub fn except(&self, keys: &[&str]) -> Self
    where
        V: Clone,
    {
        let mut out = self.inner.clone();
        for key in keys {
            out.remove(*key);
        }
        Self { inner: out }
    }

    /// Merge `other` into a new map (`other` takes precedence).
    pub fn merge(&self, other: &Self) -> Self
    where
        V: Clone,
    {
        let mut out = self.inner.clone();
        for (k, v) in &other.inner {
            out.insert(k.clone(), v.clone());
        }
        Self { inner: out }
    }

    /// Merge `defaults` into a new map (`self` takes precedence).
    pub fn reverse_merge(&self, defaults: &Self) -> Self
    where
        V: Clone,
    {
        defaults.merge(self)
    }

    /// Unwrap into the underlying `HashMap<String, V>`.
    pub fn into_inner(self) -> HashMap<String, V> {
        self.inner
    }
}

impl<V> Deref for HashWithIndifferentAccess<V> {
    type Target = HashMap<String, V>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<K, V> From<HashMap<K, V>> for HashWithIndifferentAccess<V>
where
    K: ToString,
{
    fn from(map: HashMap<K, V>) -> Self {
        let inner = map.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        Self { inner }
    }
}

impl<V> Blank for HashWithIndifferentAccess<V> {
    fn is_blank(&self) -> bool {
        self.inner.is_empty()
    }
}
