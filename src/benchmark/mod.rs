//! Benchmarking helpers mirroring `ActiveSupport::Benchmark`.

mod realtime;

pub use realtime::{measure, realtime, realtime_ms};
