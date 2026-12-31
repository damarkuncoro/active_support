use std::time::{Duration, Instant};

/// Execute `f` and return both its result and the elapsed monotonic `Duration`.
pub fn measure<R, F>(f: F) -> (R, Duration)
where
    F: FnOnce() -> R,
{
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}
