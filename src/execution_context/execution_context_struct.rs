use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;

/// Scoped execution context store mirroring `ActiveSupport::ExecutionContext`.
#[derive(Clone, Default)]
pub struct ExecutionContext {
    inner: Arc<Mutex<HashMap<String, Value>>>,
}

impl ExecutionContext {
    /// Create an empty `ExecutionContext`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a key-value pair in the context.
    pub fn set(&self, key: impl Into<String>, value: Value) {
        self.inner
            .lock()
            .expect("execution context lock poisoned")
            .insert(key.into(), value);
    }

    /// Get a cloned value for `key`.
    pub fn get(&self, key: &str) -> Option<Value> {
        self.inner
            .lock()
            .expect("execution context lock poisoned")
            .get(key)
            .cloned()
    }

    /// Remove a key from the context.
    pub fn remove(&self, key: &str) -> Option<Value> {
        self.inner
            .lock()
            .expect("execution context lock poisoned")
            .remove(key)
    }

    /// Return a cloned snapshot of all entries.
    pub fn snapshot(&self) -> HashMap<String, Value> {
        self.inner
            .lock()
            .expect("execution context lock poisoned")
            .clone()
    }

    /// Clear all entries.
    pub fn clear(&self) {
        self.inner
            .lock()
            .expect("execution context lock poisoned")
            .clear();
    }

    /// Temporarily apply `updates` while running `f`, restoring the previous
    /// values (or removing newly added keys) afterwards.
    pub fn with_values<R, F>(&self, updates: &[(&str, Value)], f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let previous: Vec<(String, Option<Value>)> = {
            let mut map = self.inner.lock().expect("execution context lock poisoned");
            let prev = updates
                .iter()
                .map(|(k, _)| ((*k).to_string(), map.get(*k).cloned()))
                .collect();
            for (k, v) in updates {
                map.insert((*k).to_string(), v.clone());
            }
            prev
        };

        let result = f();

        {
            let mut map = self.inner.lock().expect("execution context lock poisoned");
            for (k, old) in previous {
                match old {
                    Some(v) => {
                        map.insert(k, v);
                    }
                    None => {
                        map.remove(&k);
                    }
                }
            }
        }

        result
    }
}
