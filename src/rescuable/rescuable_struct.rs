type Matcher<E> = Box<dyn Fn(&E) -> bool + Send + Sync>;
type Handler<E, R> = Box<dyn Fn(&E) -> R + Send + Sync>;

/// Error handler registry mirroring `ActiveSupport::Rescuable`.
///
/// Handlers are searched in reverse registration order (most recently registered
/// wins), matching Rails' `rescue_from` precedence.
pub struct Rescuable<E, R> {
    handlers: Vec<(Matcher<E>, Handler<E, R>)>,
}

impl<E, R> Default for Rescuable<E, R> {
    fn default() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }
}

impl<E, R> Rescuable<E, R> {
    /// Create an empty `Rescuable` registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a handler invoked when `matcher(err)` returns `true`.
    pub fn rescue_from<M, H>(&mut self, matcher: M, handler: H)
    where
        M: Fn(&E) -> bool + Send + Sync + 'static,
        H: Fn(&E) -> R + Send + Sync + 'static,
    {
        self.handlers.push((Box::new(matcher), Box::new(handler)));
    }

    /// Find the most recently registered matching handler and invoke it.
    pub fn rescue_with_handler(&self, error: &E) -> Option<R> {
        for (matcher, handler) in self.handlers.iter().rev() {
            if matcher(error) {
                return Some(handler(error));
            }
        }
        None
    }
}
