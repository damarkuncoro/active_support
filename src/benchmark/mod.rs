//! Benchmarking helpers mirroring `ActiveSupport::Benchmark`.

mod measure;
mod realtime;
mod realtime_ms;

pub use measure::measure;
pub use realtime::realtime;
pub use realtime_ms::realtime_ms;
