use std::fmt;

use super::secure_compare;

/// Error returned when a rotated comparison fails to match any active or previous secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMatch;

impl fmt::Display for InvalidMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid match")
    }
}

impl std::error::Error for InvalidMatch {}

/// Zero-downtime secret rotator built on `secure_compare`, mirroring
/// `ActiveSupport::SecureCompareRotator`.
#[derive(Debug, Clone)]
pub struct SecureCompareRotator {
    value: String,
    rotated_values: Vec<String>,
}

impl SecureCompareRotator {
    /// Create a rotator with the current primary secret.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            rotated_values: Vec::new(),
        }
    }

    /// Add a previous secret accepted during rotation.
    pub fn rotate(&mut self, previous_value: impl Into<String>) {
        self.rotated_values.push(previous_value.into());
    }

    /// Compare `other` against the primary and rotated secrets in constant time.
    ///
    /// Returns `Ok(true)` if matched (invoking `on_rotation` only when a previous
    /// rotated secret matched), or `Err(InvalidMatch)` otherwise.
    pub fn secure_compare_with_callback<F>(
        &self,
        other: &str,
        on_rotation: Option<F>,
    ) -> Result<bool, InvalidMatch>
    where
        F: FnOnce(),
    {
        if secure_compare(&self.value, other) {
            return Ok(true);
        }
        if self.rotated_values.iter().any(|v| secure_compare(v, other)) {
            if let Some(cb) = on_rotation {
                cb();
            }
            return Ok(true);
        }
        Err(InvalidMatch)
    }

    /// Compare `other` without a rotation callback.
    pub fn secure_compare(&self, other: &str) -> Result<bool, InvalidMatch> {
        self.secure_compare_with_callback(other, None::<fn()>)
    }
}
