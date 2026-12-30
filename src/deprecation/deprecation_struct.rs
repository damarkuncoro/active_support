use std::sync::{Arc, Mutex};

type WarnHandler = Arc<dyn Fn(&str) + Send + Sync>;

/// Deprecation warning tracker mirroring `ActiveSupport::Deprecation`.
#[derive(Clone)]
pub struct Deprecation {
    /// Target version when deprecated features will be removed.
    pub deprecation_horizon: String,
    /// Library/gem name included in warning messages.
    pub gem_name: String,
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    silenced: bool,
    handlers: Vec<WarnHandler>,
}

impl Deprecation {
    /// Create a new `Deprecation` instance for `gem_name` targeting `deprecation_horizon`.
    pub fn new(deprecation_horizon: impl Into<String>, gem_name: impl Into<String>) -> Self {
        Self {
            deprecation_horizon: deprecation_horizon.into(),
            gem_name: gem_name.into(),
            inner: Arc::new(Mutex::new(Inner {
                silenced: false,
                handlers: Vec::new(),
            })),
        }
    }

    /// Register a handler invoked whenever a non-silenced warning is emitted.
    pub fn on_warn<F>(&self, handler: F)
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        self.inner
            .lock()
            .expect("deprecation lock poisoned")
            .handlers
            .push(Arc::new(handler));
    }

    /// Enable or disable warning silencing.
    pub fn set_silenced(&self, silenced: bool) {
        self.inner
            .lock()
            .expect("deprecation lock poisoned")
            .silenced = silenced;
    }

    /// Return whether warnings are currently silenced.
    pub fn is_silenced(&self) -> bool {
        self.inner
            .lock()
            .expect("deprecation lock poisoned")
            .silenced
    }

    /// Emit a formatted deprecation warning to all registered handlers unless silenced.
    pub fn warn(&self, message: &str) -> String {
        let formatted = format!(
            "DEPRECATION WARNING: {} (called from {}; will be removed in {} {})",
            message, self.gem_name, self.gem_name, self.deprecation_horizon
        );
        let handlers: Vec<WarnHandler> = {
            let inner = self.inner.lock().expect("deprecation lock poisoned");
            if inner.silenced {
                return formatted;
            }
            inner.handlers.iter().map(Arc::clone).collect()
        };
        for handler in handlers {
            handler(&formatted);
        }
        formatted
    }

    /// Run `f` with warnings temporarily silenced, restoring the previous flag afterwards.
    pub fn silence<R, F>(&self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let prev = {
            let mut inner = self.inner.lock().expect("deprecation lock poisoned");
            let p = inner.silenced;
            inner.silenced = true;
            p
        };
        let result = f();
        self.set_silenced(prev);
        result
    }
}
