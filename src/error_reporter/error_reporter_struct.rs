use std::sync::{Arc, Mutex};

use serde_json::Value;

/// Default source identifier for reported errors.
pub const DEFAULT_SOURCE: &str = "application";

/// Severity level for an error report, mirroring `ActiveSupport::ErrorReporter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorSeverity {
    /// Unhandled or critical error.
    Error,
    /// Handled warning.
    Warning,
    /// Informational event.
    Info,
}

#[cfg(test)]
#[path = "error_reporter_id_tests.rs"]
mod tests;

/// Structured error report passed to `ErrorReporter` subscribers.
#[derive(Debug, Clone)]
pub struct ErrorReport {
    /// Human-readable error message.
    pub message: String,
    /// Whether the error was handled/swallowed.
    pub handled: bool,
    /// Severity level.
    pub severity: ErrorSeverity,
    /// Extra contextual payload.
    pub context: Value,
    /// Error source identifier (defaults to `"application"`).
    pub source: String,
}

/// Opaque handle returned by `ErrorReporter::subscribe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorSubscriptionId(u64);

type SubscriberFn = Arc<dyn Fn(&ErrorReport) + Send + Sync>;

struct Subscriber {
    id: ErrorSubscriptionId,
    callback: SubscriberFn,
}

/// Thread-safe error reporting hub mirroring `ActiveSupport::ErrorReporter`.
#[derive(Clone, Default)]
pub struct ErrorReporter {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Default)]
struct Inner {
    next_id: u64,
    subscribers: Vec<Subscriber>,
}

impl ErrorReporter {
    /// Create a new `ErrorReporter`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscribe a callback to receive all reported errors.
    pub fn subscribe<F>(&self, callback: F) -> ErrorSubscriptionId
    where
        F: Fn(&ErrorReport) + Send + Sync + 'static,
    {
        let mut inner = self.inner.lock().expect("error reporter lock poisoned");
        let id = loop {
            inner.next_id = inner.next_id.wrapping_add(1);
            let candidate = ErrorSubscriptionId(inner.next_id);
            if inner
                .subscribers
                .iter()
                .all(|subscriber| subscriber.id != candidate)
            {
                break candidate;
            }
        };
        inner.subscribers.push(Subscriber {
            id,
            callback: Arc::new(callback),
        });
        id
    }

    /// Unsubscribe a callback by its handle.
    pub fn unsubscribe(&self, id: ErrorSubscriptionId) -> bool {
        let mut inner = self.inner.lock().expect("error reporter lock poisoned");
        let before = inner.subscribers.len();
        inner.subscribers.retain(|s| s.id != id);
        inner.subscribers.len() != before
    }

    /// Report an error message to all subscribers.
    pub fn report(
        &self,
        message: impl Into<String>,
        handled: bool,
        severity: ErrorSeverity,
        context: Value,
        source: &str,
    ) {
        let report = ErrorReport {
            message: message.into(),
            handled,
            severity,
            context,
            source: source.to_string(),
        };
        let callbacks: Vec<SubscriberFn> = {
            let inner = self.inner.lock().expect("error reporter lock poisoned");
            inner
                .subscribers
                .iter()
                .map(|s| Arc::clone(&s.callback))
                .collect()
        };
        for cb in callbacks {
            cb(&report);
        }
    }

    /// Run `f`, reporting and swallowing any `Err` (returning `fallback` if provided).
    pub fn handle<T, E, F>(
        &self,
        severity: ErrorSeverity,
        context: Value,
        source: &str,
        fallback: Option<T>,
        f: F,
    ) -> Option<T>
    where
        E: std::fmt::Display,
        F: FnOnce() -> Result<T, E>,
    {
        match f() {
            Ok(v) => Some(v),
            Err(e) => {
                self.report(e.to_string(), true, severity, context, source);
                fallback
            }
        }
    }

    /// Run `f`, reporting any `Err` as unhandled while returning the original `Result`.
    pub fn record<T, E, F>(
        &self,
        severity: ErrorSeverity,
        context: Value,
        source: &str,
        f: F,
    ) -> Result<T, E>
    where
        E: std::fmt::Display,
        F: FnOnce() -> Result<T, E>,
    {
        match f() {
            Ok(v) => Ok(v),
            Err(e) => {
                self.report(e.to_string(), false, severity, context, source);
                Err(e)
            }
        }
    }
}
