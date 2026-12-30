use std::collections::HashMap;

/// Options container that inherits defaults from a parent map while tracking
/// local overrides, mirroring `ActiveSupport::InheritableOptions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InheritableOptions<V> {
    parent: HashMap<String, V>,
    own: HashMap<String, V>,
}

impl<V> Default for InheritableOptions<V> {
    fn default() -> Self {
        Self {
            parent: HashMap::new(),
            own: HashMap::new(),
        }
    }
}

impl<V: Clone> InheritableOptions<V> {
    /// Create a new `InheritableOptions` backed by `parent`.
    pub fn new(parent: HashMap<String, V>) -> Self {
        Self {
            parent,
            own: HashMap::new(),
        }
    }

    /// Set an option locally without modifying the inherited parent map.
    pub fn set(&mut self, key: impl Into<String>, value: V) -> Option<V> {
        self.own.insert(key.into(), value)
    }

    /// Retrieve an option from local overrides, falling back to the parent.
    pub fn get(&self, key: &str) -> Option<&V> {
        self.own.get(key).or_else(|| self.parent.get(key))
    }

    /// Return `true` if `key` exists either locally or in the parent.
    pub fn contains_key(&self, key: &str) -> bool {
        self.own.contains_key(key) || self.parent.contains_key(key)
    }

    /// Return `true` if `key` exists in the parent AND has been overridden locally.
    pub fn is_overridden(&self, key: &str) -> bool {
        self.parent.contains_key(key) && self.own.contains_key(key)
    }

    /// Return a merged `HashMap` with local values taking precedence over parent.
    pub fn to_map(&self) -> HashMap<String, V> {
        let mut merged = self.parent.clone();
        for (k, v) in &self.own {
            merged.insert(k.clone(), v.clone());
        }
        merged
    }

    /// Create a child `InheritableOptions` that inherits the current merged view.
    pub fn inheritable_copy(&self) -> Self {
        Self::new(self.to_map())
    }
}
