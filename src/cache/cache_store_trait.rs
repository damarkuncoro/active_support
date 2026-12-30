use std::time::Duration;

/// Common interface for cache stores, mirroring `ActiveSupport::Cache::Store`.
pub trait CacheStore<V: Clone> {
    /// Read a cached value by key, returning `None` if missing or expired.
    fn read(&self, key: &str) -> Option<V>;

    /// Write a value with no expiration.
    fn write(&self, key: &str, value: V);

    /// Write a value that expires after `ttl`.
    fn write_with_ttl(&self, key: &str, value: V, ttl: Duration);

    /// Return `true` if `key` exists and is not expired.
    fn exist(&self, key: &str) -> bool {
        self.read(key).is_some()
    }

    /// Delete `key`, returning `true` if it was present.
    fn delete(&self, key: &str) -> bool;

    /// Remove all entries from the store.
    fn clear(&self);

    /// Fetch value for `key`, computing and caching it with `f` on a miss.
    fn fetch<F>(&self, key: &str, f: F) -> V
    where
        F: FnOnce() -> V,
    {
        if let Some(val) = self.read(key) {
            return val;
        }
        let val = f();
        self.write(key, val.clone());
        val
    }

    /// Fetch value for `key`, computing and caching it with `ttl` on a miss.
    fn fetch_with_ttl<F>(&self, key: &str, ttl: Duration, f: F) -> V
    where
        F: FnOnce() -> V,
    {
        if let Some(val) = self.read(key) {
            return val;
        }
        let val = f();
        self.write_with_ttl(key, val.clone(), ttl);
        val
    }
}
