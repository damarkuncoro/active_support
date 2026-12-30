//! Numeric core extensions from ActiveSupport.

use chrono::{DateTime, Duration, Utc};

mod duration_ext;
mod impl_int;
mod impl_float;

pub use duration_ext::DurationExt;

/// Numeric core extensions from ActiveSupport.
pub trait NumericExt {
    /// Bytes.
    fn bytes(&self) -> i64;
    /// Kilobytes.
    fn kilobytes(&self) -> i64;
    /// Megabytes.
    fn megabytes(&self) -> i64;
    /// Gigabytes.
    fn gigabytes(&self) -> i64;
    /// Terabytes.
    fn terabytes(&self) -> i64;
    /// Petabytes.
    fn petabytes(&self) -> i64;
    /// Exabytes.
    fn exabytes(&self) -> i64;

    /// Seconds.
    fn seconds(&self) -> Duration;
    /// Minutes.
    fn minutes(&self) -> Duration;
    /// Hours.
    fn hours(&self) -> Duration;
    /// Days.
    fn days(&self) -> Duration;
    /// Weeks.
    fn weeks(&self) -> Duration;
    /// Months.
    fn months(&self) -> Duration;
    /// Years.
    fn years(&self) -> Duration;

    /// Ago.
    fn ago(&self) -> DateTime<Utc>;
    /// Since.
    fn since(&self, base: DateTime<Utc>) -> DateTime<Utc>;
    /// Until.
    fn until(&self, base: DateTime<Utc>) -> DateTime<Utc>;
}
