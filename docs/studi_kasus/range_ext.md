# Studi kasus: `range_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `range_ext`.

**Ringkasan:** Range core extensions from ActiveSupport (`core_ext/range`).

## API utama

- `pub use covers_range:: { ... }`
- `pub use overlaps:: { ... }`
- `pub use range_ext_trait::RangeExt;`
- `pub use sole_error::SoleItemExpectedError;`
- `pub use to_fs:: { ... }`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    let r = 1..5;
    println!("{}", r.overlaps(&(3..8)));
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
