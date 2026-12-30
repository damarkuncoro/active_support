use chrono::Duration;

/// Duration unit conversions.
pub trait TimeDurationExt {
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
    /// Months (30-day approximation).
    fn months(&self) -> Duration;
    /// Years (365-day approximation).
    fn years(&self) -> Duration;
}
