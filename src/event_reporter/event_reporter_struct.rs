use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

/// Structured event record emitted by `EventReporter::notify`.
#[derive(Debug, Clone)]
pub struct EventRecord {
    /// Event name (e.g. `"user_created"`).
    pub name: String,
    /// Event payload.
    pub payload: Value,
    /// Unix timestamp in nanoseconds.
    pub timestamp_nanos: u128,
    /// Tags/context attached when the event was emitted.
    pub context: Map<String, Value>,
}

#[cfg(test)]
#[path = "event_reporter_id_tests.rs"]
mod tests;

/// Opaque handle returned by `EventReporter::subscribe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventSubscriptionId(u64);

type Listener = Arc<dyn Fn(&EventRecord) + Send + Sync>;

struct Subscriber {
    id: EventSubscriptionId,
    callback: Listener,
}

/// Thread-safe structured event reporter mirroring `ActiveSupport::EventReporter`.
#[derive(Clone, Default)]
pub struct EventReporter {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Default)]
struct Inner {
    next_id: u64,
    context: Map<String, Value>,
    subscribers: Vec<Subscriber>,
}

impl EventReporter {
    /// Create a new `EventReporter`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscribe a callback to receive emitted events.
    pub fn subscribe<F>(&self, callback: F) -> EventSubscriptionId
    where
        F: Fn(&EventRecord) + Send + Sync + 'static,
    {
        let mut inner = self.inner.lock().expect("event reporter lock poisoned");
        let id = loop {
            inner.next_id = inner.next_id.wrapping_add(1);
            let candidate = EventSubscriptionId(inner.next_id);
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
    pub fn unsubscribe(&self, id: EventSubscriptionId) -> bool {
        let mut inner = self.inner.lock().expect("event reporter lock poisoned");
        let before = inner.subscribers.len();
        inner.subscribers.retain(|s| s.id != id);
        inner.subscribers.len() != before
    }

    /// Set context fields attached to subsequent events.
    pub fn set_context(&self, key: impl Into<String>, value: Value) {
        let mut inner = self.inner.lock().expect("event reporter lock poisoned");
        inner.context.insert(key.into(), value);
    }

    /// Clear all attached context fields.
    pub fn clear_context(&self) {
        let mut inner = self.inner.lock().expect("event reporter lock poisoned");
        inner.context.clear();
    }

    /// Emit a structured event to all subscribers.
    pub fn notify(&self, name: impl Into<String>, payload: Value) {
        let timestamp_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);

        let (context, callbacks): (Map<String, Value>, Vec<Listener>) = {
            let inner = self.inner.lock().expect("event reporter lock poisoned");
            (
                inner.context.clone(),
                inner
                    .subscribers
                    .iter()
                    .map(|s| Arc::clone(&s.callback))
                    .collect(),
            )
        };

        let record = EventRecord {
            name: name.into(),
            payload,
            timestamp_nanos,
            context,
        };
        for cb in callbacks {
            cb(&record);
        }
    }
}
