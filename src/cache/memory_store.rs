use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::CacheStore;

#[derive(Debug)]
struct Entry<V> {
    value: V,
    expires_at: Option<Instant>,
}

impl<V> Entry<V> {
    fn is_expired(&self, now: Instant) -> bool {
        self.expires_at.is_some_and(|exp| now >= exp)
    }
}

/// Thread-safe in-memory cache store mirroring `ActiveSupport::Cache::MemoryStore`.
#[derive(Debug, Clone)]
pub struct MemoryStore<V> {
    inner: Arc<Mutex<HashMap<String, Entry<V>>>>,
}

impl<V> Default for MemoryStore<V> {
    fn default() -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl<V> MemoryStore<V> {
    /// Create a new empty `MemoryStore`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Remove all expired entries proactively, mirroring `MemoryStore#cleanup`.
    pub fn cleanup(&self) {
        let now = Instant::now();
        let mut map = self.inner.lock().expect("cache lock poisoned");
        map.retain(|_, entry| !entry.is_expired(now));
    }

    /// Current number of stored entries (including not-yet-cleaned expired ones).
    pub fn len(&self) -> usize {
        self.inner.lock().expect("cache lock poisoned").len()
    }

    /// Return `true` if no entries are stored.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<V: Clone> CacheStore<V> for MemoryStore<V> {
    fn read(&self, key: &str) -> Option<V> {
        let now = Instant::now();
        let mut map = self.inner.lock().expect("cache lock poisoned");
        if let Some(entry) = map.get(key) {
            if entry.is_expired(now) {
                map.remove(key);
                None
            } else {
                Some(entry.value.clone())
            }
        } else {
            None
        }
    }

    fn write(&self, key: &str, value: V) {
        let mut map = self.inner.lock().expect("cache lock poisoned");
        map.insert(
            key.to_string(),
            Entry {
                value,
                expires_at: None,
            },
        );
    }

    fn write_with_ttl(&self, key: &str, value: V, ttl: Duration) {
        let mut map = self.inner.lock().expect("cache lock poisoned");
        map.insert(
            key.to_string(),
            Entry {
                value,
                expires_at: Instant::now().checked_add(ttl),
            },
        );
    }

    fn delete(&self, key: &str) -> bool {
        let mut map = self.inner.lock().expect("cache lock poisoned");
        map.remove(key).is_some()
    }

    fn clear(&self) {
        let mut map = self.inner.lock().expect("cache lock poisoned");
        map.clear();
    }
}
