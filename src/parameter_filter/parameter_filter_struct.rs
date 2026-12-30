use serde_json::{Map, Value};

/// Default replacement mask used by `ParameterFilter`.
pub const FILTERED: &str = "[FILTERED]";

/// Filters sensitive keys out of JSON objects/maps, mirroring
/// `ActiveSupport::ParameterFilter`.
///
/// Patterns are matched case-insensitively. Patterns containing `.` match
/// against the full dot-separated key path (e.g. `"credit_card.number"`).
#[derive(Debug, Clone)]
pub struct ParameterFilter {
    simple_patterns: Vec<String>,
    deep_patterns: Vec<String>,
    mask: String,
}

impl ParameterFilter {
    /// Create a new `ParameterFilter` using `"[FILTERED]"` as the mask.
    pub fn new(filters: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self::with_mask(filters, FILTERED)
    }

    /// Create a new `ParameterFilter` with a custom replacement mask.
    pub fn with_mask(
        filters: impl IntoIterator<Item = impl Into<String>>,
        mask: impl Into<String>,
    ) -> Self {
        let mut simple_patterns = Vec::new();
        let mut deep_patterns = Vec::new();
        for item in filters {
            let s = item.into().to_lowercase();
            if s.contains('.') {
                deep_patterns.push(s);
            } else {
                simple_patterns.push(s);
            }
        }
        Self {
            simple_patterns,
            deep_patterns,
            mask: mask.into(),
        }
    }

    /// Filter a `serde_json::Value` recursively, replacing matching values with the mask.
    pub fn filter(&self, value: &Value) -> Value {
        if self.simple_patterns.is_empty() && self.deep_patterns.is_empty() {
            return value.clone();
        }
        match value {
            Value::Object(map) => self.filter_map(map, None),
            _ => value.clone(),
        }
    }

    /// Filter a single `(key, value)` pair.
    pub fn filter_param(&self, key: &str, value: &Value) -> Value {
        if self.simple_patterns.is_empty() && self.deep_patterns.is_empty() {
            return value.clone();
        }
        self.value_for_key(key, value, None)
    }

    fn filter_map(&self, map: &Map<String, Value>, parent_key: Option<&str>) -> Value {
        let mut out = Map::with_capacity(map.len());
        for (k, v) in map {
            out.insert(k.clone(), self.value_for_key(k, v, parent_key));
        }
        Value::Object(out)
    }

    fn value_for_key(&self, key: &str, value: &Value, parent_key: Option<&str>) -> Value {
        let key_lower = key.to_lowercase();
        let full_key = match parent_key {
            Some(p) => format!("{}.{}", p, key_lower),
            None => key_lower.clone(),
        };

        let matched_simple = self.simple_patterns.iter().any(|p| key_lower.contains(p));
        // Deep patterns are matched against the full dotted key path. Rails
        // applies the pattern anywhere in that path, so use substring matching.
        let matched_deep = self.deep_patterns.iter().any(|p| full_key.contains(p));

        if matched_simple || matched_deep {
            return Value::String(self.mask.clone());
        }

        match value {
            Value::Object(map) => self.filter_map(map, Some(&full_key)),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| match item {
                        Value::Object(map) => self.filter_map(map, Some(&full_key)),
                        _ => self.value_for_key(key, item, parent_key),
                    })
                    .collect(),
            ),
            _ => value.clone(),
        }
    }
}
