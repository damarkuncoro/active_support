use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

use serde_json::Value;

use super::Event;

/// Opaque handle returned by `Notifications::subscribe` for unsubscribing later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(u64);

type Listener = Arc<dyn Fn(&Event) + Send + Sync>;

struct Subscriber {
    id: SubscriptionId,
    pattern: Option<String>,
    callback: Listener,
}

struct SubscriptionCleanup<'a> {
    notifications: &'a Notifications,
    id: SubscriptionId,
}

impl Drop for SubscriptionCleanup<'_> {
    fn drop(&mut self) {
        self.notifications.unsubscribe(self.id);
    }
}

/// Thread-safe instrumentation bus mirroring `ActiveSupport::Notifications`.
#[derive(Clone, Default)]
pub struct Notifications {
    inner: Arc<Mutex<NotificationsInner>>,
}

#[derive(Default)]
struct NotificationsInner {
    next_id: u64,
    subscribers: Vec<Subscriber>,
}

impl Notifications {
    /// Create a new `Notifications` bus.
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscribe to events matching `pattern` (`None` matches all events).
    pub fn subscribe<F>(&self, pattern: Option<&str>, callback: F) -> SubscriptionId
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        let mut inner = self.inner.lock().expect("notifications lock poisoned");
        let id = loop {
            inner.next_id = inner.next_id.wrapping_add(1);
            let candidate = SubscriptionId(inner.next_id);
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
            pattern: pattern.map(ToOwned::to_owned),
            callback: Arc::new(callback),
        });
        id
    }

    /// Remove a subscription by its `SubscriptionId`.
    pub fn unsubscribe(&self, id: SubscriptionId) -> bool {
        let mut inner = self.inner.lock().expect("notifications lock poisoned");
        let before = inner.subscribers.len();
        inner.subscribers.retain(|s| s.id != id);
        inner.subscribers.len() != before
    }

    /// Run `f`, measure its execution time, and notify matching subscribers.
    pub fn instrument<R, F>(&self, name: &str, payload: Value, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let started = SystemTime::now();
        let start_instant = Instant::now();
        let result = f();
        let elapsed = start_instant.elapsed();
        let finished = SystemTime::now();

        let event = Event {
            name: name.to_string(),
            started,
            finished,
            elapsed,
            payload,
        };

        let callbacks: Vec<Listener> = {
            let inner = self.inner.lock().expect("notifications lock poisoned");
            inner
                .subscribers
                .iter()
                .filter(|s| match &s.pattern {
                    Some(pat) => s_matches(pat, name),
                    None => true,
                })
                .map(|s| Arc::clone(&s.callback))
                .collect()
        };

        for cb in callbacks {
            cb(&event);
        }

        result
    }

    /// Temporarily subscribe while running `f`, then automatically unsubscribe.
    pub fn subscribed<R, F, G>(&self, pattern: Option<&str>, callback: F, f: G) -> R
    where
        F: Fn(&Event) + Send + Sync + 'static,
        G: FnOnce() -> R,
    {
        let id = self.subscribe(pattern, callback);
        let _cleanup = SubscriptionCleanup {
            notifications: self,
            id,
        };
        f()
    }
}

fn s_matches(pattern: &str, name: &str) -> bool {
    name == pattern || name.contains(pattern)
}

#[cfg(test)]
#[path = "notifications_id_tests.rs"]
mod tests;
