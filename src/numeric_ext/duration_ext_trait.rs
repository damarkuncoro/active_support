use chrono::{DateTime, Duration, Utc};

/// Relative time helpers for `chrono::Duration`.
pub trait DurationExt {
    /// Returns `Utc::now() - self`.
    fn ago(&self) -> DateTime<Utc>;
    /// Returns `base + self`.
    fn since(&self, base: DateTime<Utc>) -> DateTime<Utc>;
    /// Returns `base - self`.
    fn until(&self, base: DateTime<Utc>) -> DateTime<Utc>;
}

impl DurationExt for Duration {
    fn ago(&self) -> DateTime<Utc> {
        Utc::now() - *self
    }
    fn since(&self, base: DateTime<Utc>) -> DateTime<Utc> {
        base + *self
    }
    fn until(&self, base: DateTime<Utc>) -> DateTime<Utc> {
        base - *self
    }
}
