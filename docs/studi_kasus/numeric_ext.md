# Studi kasus: `numeric_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `numeric_ext`.

**Ringkasan:** Numeric core extensions from ActiveSupport.

## API utama

- `pub use byte_size_ext_trait::ByteSizeExt;`
- `pub use duration_ext_trait::DurationExt;`
- `pub use integer_ext_trait::IntegerExt;`
- `pub use numeric_ext_trait::NumericExt;`
- `pub use relative_time_ext_trait::RelativeTimeExt;`
- `pub use time_duration_ext_trait::TimeDurationExt;`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", 2.kilobytes());
    println!("{}", 3.megabytes());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
