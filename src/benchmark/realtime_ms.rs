use super::measure;

/// Return elapsed monotonic milliseconds for executing `f`.
///
/// Mirrors `ActiveSupport::Benchmark.realtime(:float_millisecond)`.
pub fn realtime_ms<R, F>(f: F) -> f64
where
    F: FnOnce() -> R,
{
    measure(f).1.as_secs_f64() * 1000.0
}
