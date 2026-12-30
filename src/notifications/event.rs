use std::time::{Duration, SystemTime};

use serde_json::Value;

/// An instrumentation event emitted by `Notifications::instrument`.
#[derive(Debug, Clone)]
pub struct Event {
    /// Event name (e.g. `"sql.active_record"`).
    pub name: String,
    /// Wall-clock start time.
    pub started: SystemTime,
    /// Wall-clock finish time.
    pub finished: SystemTime,
    /// Elapsed monotonic duration.
    pub elapsed: Duration,
    /// Event payload.
    pub payload: Value,
}

impl Event {
    /// Elapsed duration in milliseconds, matching Rails' `Event#duration`.
    pub fn duration_ms(&self) -> f64 {
        self.elapsed.as_secs_f64() * 1000.0
    }
}
