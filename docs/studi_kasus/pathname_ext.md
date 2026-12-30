# Studi kasus: `pathname_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `pathname_ext`.

**Ringkasan:** Pathname core extensions from ActiveSupport (`core_ext/pathname`).

## API utama

- `pub use existence::existence;`
- `pub use pathname_ext_trait::PathnameExt;`

## Contoh penggunaan

```rust
use active_support::prelude::*;
use std::path::Path;

fn main() {
    let p = Path::new("src/lib.rs");
    println!("{}", p.existence().is_some());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
