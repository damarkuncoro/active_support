use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type HookFn<T> = Arc<dyn Fn(&T) + Send + Sync>;

struct HookEntry<T> {
    callback: HookFn<T>,
    run_once: bool,
    has_run: bool,
}

/// Thread-safe lazy load hook registry mirroring `ActiveSupport::LazyLoadHooks`.
///
/// Hooks registered via `on_load` execute when `run_load_hooks` is called for the
/// same component name; if the component has already loaded, the hook runs
/// immediately.
#[derive(Clone)]
pub struct LazyLoadHooks<T> {
    inner: Arc<Mutex<Inner<T>>>,
}

struct Inner<T> {
    hooks: HashMap<String, Vec<HookEntry<T>>>,
    loaded: HashMap<String, Vec<T>>,
}

impl<T> Default for LazyLoadHooks<T> {
    fn default() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner {
                hooks: HashMap::new(),
                loaded: HashMap::new(),
            })),
        }
    }
}

impl<T: Clone> LazyLoadHooks<T> {
    /// Create a new empty `LazyLoadHooks` registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a hook for `name`. If `name` has already loaded, executes immediately.
    pub fn on_load<F>(&self, name: &str, run_once: bool, callback: F)
    where
        F: Fn(&T) + Send + Sync + 'static,
    {
        let cb: HookFn<T> = Arc::new(callback);
        let mut to_run: Vec<T> = Vec::new();
        let mut has_run = false;

        {
            let mut inner = self.inner.lock().expect("lazy load hooks lock poisoned");
            if let Some(bases) = inner.loaded.get(name) {
                for base in bases {
                    if run_once && has_run {
                        break;
                    }
                    to_run.push(base.clone());
                    has_run = true;
                }
            }
            inner
                .hooks
                .entry(name.to_string())
                .or_default()
                .push(HookEntry {
                    callback: Arc::clone(&cb),
                    run_once,
                    has_run,
                });
        }

        for base in &to_run {
            cb(base);
        }
    }

    /// Mark `name` as loaded with `base` and run all registered hooks for `name`.
    pub fn run_load_hooks(&self, name: &str, base: T) {
        let callbacks: Vec<HookFn<T>> = {
            let mut inner = self.inner.lock().expect("lazy load hooks lock poisoned");
            inner
                .loaded
                .entry(name.to_string())
                .or_default()
                .push(base.clone());
            match inner.hooks.get_mut(name) {
                Some(entries) => entries
                    .iter_mut()
                    .filter_map(|entry| {
                        if entry.run_once && entry.has_run {
                            None
                        } else {
                            entry.has_run = true;
                            Some(Arc::clone(&entry.callback))
                        }
                    })
                    .collect(),
                None => Vec::new(),
            }
        };

        for cb in callbacks {
            cb(&base);
        }
    }

    /// Return `true` if `run_load_hooks` has been called at least once for `name`.
    pub fn is_loaded(&self, name: &str) -> bool {
        let inner = self.inner.lock().expect("lazy load hooks lock poisoned");
        inner.loaded.contains_key(name)
    }
}
