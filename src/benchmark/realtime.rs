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

/// Return elapsed monotonic seconds for executing `f`.
///
/// Mirrors `ActiveSupport::Benchmark.realtime` (default `:float_second`).
pub fn realtime<R, F>(f: F) -> f64
where
    F: FnOnce() -> R,
{
    measure(f).1.as_secs_f64()
}

/// Return elapsed monotonic milliseconds for executing `f`.
///
/// Mirrors `ActiveSupport::Benchmark.realtime(:float_millisecond)`.
pub fn realtime_ms<R, F>(f: F) -> f64
where
    F: FnOnce() -> R,
{
    measure(f).1.as_secs_f64() * 1000.0
}
