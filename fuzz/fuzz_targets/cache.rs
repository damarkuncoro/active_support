#![no_main]

use active_support::cache::{CacheStore, MemoryStore};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let store = MemoryStore::new();
    let key = String::from_utf8_lossy(data).into_owned();
    let ttl = data
        .get(..8)
        .and_then(|bytes| bytes.try_into().ok())
        .map(u64::from_le_bytes)
        .unwrap_or(u64::MAX);
    store.write(&key, data.to_vec());
    let _ = store.read(&key);
    store.write_with_ttl(&key, data.to_vec(), std::time::Duration::from_secs(ttl));
    let _ = store.read(&key);
    store.cleanup();
});
