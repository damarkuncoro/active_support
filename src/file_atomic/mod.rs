//! Atomic file write helper from `core_ext/file/atomic.rb`.

mod atomic_write;
mod unique_temp_path;

pub use atomic_write::atomic_write;
