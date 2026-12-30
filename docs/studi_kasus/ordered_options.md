# Studi kasus: `ordered_options`

Modul ini adalah port Rust dari fitur ActiveSupport `ordered_options`.

**Ringkasan:** `ActiveSupport::OrderedOptions` port.

## API utama

- `pub use inheritable_options::InheritableOptions;`
- `pub use ordered_options_struct::OrderedOptions;`

## Contoh penggunaan

```rust
use active_support::ordered_options::OrderedOptions;

fn main() {
    let mut opts = OrderedOptions::new();
    opts.set("verbose", true);
    println!("{:?}", opts.get("verbose"));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
