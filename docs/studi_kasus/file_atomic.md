# Studi kasus: `file_atomic`

Modul ini adalah port Rust dari fitur ActiveSupport `file_atomic`.

**Ringkasan:** Atomic file write helper from `core_ext/file/atomic.rb`.

## API utama

- `pub use atomic_write::atomic_write;`

## Contoh penggunaan

```rust
use active_support::file_atomic;

fn main() {
    file_atomic::atomic_write("tmp.txt", b"hello").unwrap();
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
