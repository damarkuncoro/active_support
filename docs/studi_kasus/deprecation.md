# Studi kasus: `deprecation`

Modul ini adalah port Rust dari fitur ActiveSupport `deprecation`.

**Ringkasan:** `ActiveSupport::Deprecation` port.

## API utama

- `pub use deprecation_struct::Deprecation;`

## Contoh penggunaan

```rust
use active_support::deprecation::Deprecation;

fn main() {
    let d = Deprecation::new("2.0", "old");
    let _ = d;
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
