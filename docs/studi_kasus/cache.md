# Studi kasus: `cache`

Modul ini adalah port Rust dari fitur ActiveSupport `cache`.

**Ringkasan:** `ActiveSupport::Cache` store trait and thread-safe `MemoryStore`.

## API utama

- `pub use cache_store_trait::CacheStore;`
- `pub use memory_store::MemoryStore;`

## Contoh penggunaan

```rust
use active_support::cache::MemoryStore;
use active_support::cache::CacheStore;

fn main() {
    let mut store = MemoryStore::new();
    store.write("key", "value");
    println!("{:?}", store.read("key"));
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
