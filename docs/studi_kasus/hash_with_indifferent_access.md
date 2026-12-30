# Studi kasus: `hash_with_indifferent_access`

Modul ini adalah port Rust dari fitur ActiveSupport `hash_with_indifferent_access`.

**Ringkasan:** `ActiveSupport::HashWithIndifferentAccess` port.

## API utama

- `pub use hash_with_indifferent_access_struct::HashWithIndifferentAccess;`

## Contoh penggunaan

```rust
use active_support::hash_with_indifferent_access::HashWithIndifferentAccess;

fn main() {
    let mut h = HashWithIndifferentAccess::new();
    h.insert("key", 1);
    println!("{:?}", h.get("key"));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
