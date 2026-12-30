# Studi kasus: `time_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `time_ext`.

**Ringkasan:** Time/Date core extensions from ActiveSupport.

## API utama

- `pub use date_ext_trait::DateExt;`
- `pub use time_ext_trait::TimeExt;`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    let t = "2026-01-01".parse::<chrono::NaiveDate>().unwrap();
    println!("{:?}", t.beginning_of_month());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
