# Studi kasus: `tagged_logging`

Modul ini adalah port Rust dari fitur ActiveSupport `tagged_logging`.

**Ringkasan:** `ActiveSupport::TaggedLogging::TagStack` port.

## API utama

- `pub use tag_stack::TagStack;`

## Contoh penggunaan

```rust
use active_support::tagged_logging::TagStack;

fn main() {
    let tags = TagStack::new();
    println!("{:?}", tags);
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
