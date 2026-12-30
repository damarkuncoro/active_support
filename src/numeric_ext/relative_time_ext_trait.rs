use super::{DurationExt, TimeDurationExt};
use chrono::{DateTime, Utc};

/// Relative time helpers built on top of `TimeDurationExt`.
pub trait RelativeTimeExt: TimeDurationExt {
    /// Returns `Utc::now() - self.seconds()`.
    fn ago(&self) -> DateTime<Utc> {
        self.seconds().ago()
    }
    /// Returns `base + self.seconds()`.
    fn since(&self, base: DateTime<Utc>) -> DateTime<Utc> {
        self.seconds().since(base)
    }
    /// Returns `base - self.seconds()`.
    fn until(&self, base: DateTime<Utc>) -> DateTime<Utc> {
        self.seconds().until(base)
    }
}

impl<T: TimeDurationExt> RelativeTimeExt for T {}
