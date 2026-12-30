use chrono::{DateTime, Duration, Utc};

/// Duration helpers.
pub trait DurationExt {
    /// Ago.
    fn ago(&self) -> DateTime<Utc>;
    /// Since.
    fn since(&self, base: DateTime<Utc>) -> DateTime<Utc>;
    /// Until.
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
