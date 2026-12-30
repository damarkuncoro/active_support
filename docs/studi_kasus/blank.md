# Studi kasus: `blank`

Modul ini adalah port Rust dari fitur ActiveSupport `blank`.

**Ringkasan:** `blank?`, `present?` and `presence` from ActiveSupport.

## API utama

- `pub use blank_trait::{Blank, Present};`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", "   ".is_blank());      // true
    println!("{:?}", "x".presence());   // Some("x")
}
```

## Referensi uji

- `tests/array/main.rs`
- `tests/blank/main.rs`
- `tests/utilities/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
