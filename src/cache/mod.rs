//! `ActiveSupport::Cache` store trait and thread-safe `MemoryStore`.

mod cache_store_trait;
mod memory_store;

pub use cache_store_trait::CacheStore;
pub use memory_store::MemoryStore;
