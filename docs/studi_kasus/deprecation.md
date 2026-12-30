# Studi kasus: `deprecation`

Modul ini adalah port Rust dari fitur ActiveSupport `deprecation`.

**Ringkasan:** `ActiveSupport::Deprecation` port.

## API utama

- `pub use deprecation_struct::Deprecation;`

## Contoh penggunaan

```rust
use active_support::deprecation::Deprecation;

fn main() {
    let d = Deprecation::new("2.0", "active_support");
    let msg = d.warn("old_api is deprecated");
    println!("{}", msg);
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
