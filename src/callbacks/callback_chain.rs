type BeforeFn<T> = Box<dyn Fn(&mut T) -> bool>;
type AfterFn<T> = Box<dyn Fn(&mut T)>;

/// Typed lifecycle callback chain supporting `before` (haltable) and `after` hooks,
/// mirroring `ActiveSupport::Callbacks`.
pub struct CallbackChain<T> {
    before: Vec<BeforeFn<T>>,
    after: Vec<AfterFn<T>>,
}

impl<T> Default for CallbackChain<T> {
    fn default() -> Self {
        Self {
            before: Vec::new(),
            after: Vec::new(),
        }
    }
}

impl<T> CallbackChain<T> {
    /// Create an empty callback chain.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a `before` callback. Returning `false` halts execution of the chain.
    pub fn before<F>(&mut self, callback: F)
    where
        F: Fn(&mut T) -> bool + 'static,
    {
        self.before.push(Box::new(callback));
    }

    /// Register an `after` callback (runs in reverse registration order, matching Rails).
    pub fn after<F>(&mut self, callback: F)
    where
        F: Fn(&mut T) + 'static,
    {
        self.after.push(Box::new(callback));
    }

    /// Execute `before` hooks, then `action`, then `after` hooks.
    ///
    /// Returns `None` if a `before` callback returned `false` (halting the chain).
    pub fn run<R, F>(&self, target: &mut T, action: F) -> Option<R>
    where
        F: FnOnce(&mut T) -> R,
    {
        for hook in &self.before {
            if !hook(target) {
                return None;
            }
        }
        let result = action(target);
        for hook in self.after.iter().rev() {
            hook(target);
        }
        Some(result)
    }
}
