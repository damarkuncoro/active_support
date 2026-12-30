# Studi kasus: `execution_context`

Modul ini adalah port Rust dari fitur ActiveSupport `execution_context`.

**Ringkasan:** `ActiveSupport::ExecutionContext` port.

## API utama

- `pub use execution_context_struct::ExecutionContext;`

## Contoh penggunaan

```rust
use active_support::execution_context::ExecutionContext;

fn main() {
    let ctx = ExecutionContext::new();
    let _ = ctx;
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
