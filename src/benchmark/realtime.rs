use super::measure;

/// Return elapsed monotonic seconds for executing `f`.
///
/// Mirrors `ActiveSupport::Benchmark.realtime` (default `:float_second`).
pub fn realtime<R, F>(f: F) -> f64
where
    F: FnOnce() -> R,
{
    measure(f).1.as_secs_f64()
}
