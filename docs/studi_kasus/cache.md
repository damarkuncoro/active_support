# Studi kasus: `cache`

Modul ini adalah port Rust dari fitur ActiveSupport `cache`.

**Ringkasan:** `ActiveSupport::Cache` store trait and thread-safe `MemoryStore`.

## API utama

- `pub use cache_store_trait::CacheStore;`
- `pub use memory_store::MemoryStore;`

## Contoh penggunaan

```rust
use active_support_rs::cache::MemoryStore;
use active_support_rs::cache::CacheStore;

fn main() {
    let mut store = MemoryStore::new();
    store.write("key", "value");
    println!("{:?}", store.read("key"));
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `MemoryStore` menyimpan nilai dalam cache bersama TTL opsional. | Memungkinkan penyimpanan cepat di memori dengan akses thread-safe. | Pengguna aplikasi dan kontributor. | Saat menyimpan nilai sementara atau membaca ulang hasil. | `active_support_rs::cache::{MemoryStore, CacheStore}`. | Gunakan `write_with_ttl` untuk masa berlaku; TTL yang tidak bisa direpresentasikan oleh `Instant` diperlakukan sebagai tanpa kedaluwarsa. |
| Pemeriksaan parity menilai kesesuaian perilaku yang ditiru. | Membantu menjaga port tetap konsisten dengan ActiveSupport. | Kontributor. | Saat mengubah cache atau perilaku TTL. | Tes parity di `tests/`. | Jalankan `cargo test --test parity -- --ignored`. |
