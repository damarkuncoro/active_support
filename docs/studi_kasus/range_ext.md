# Studi kasus: `range_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `range_ext`.

**Ringkasan:** Range core extensions from ActiveSupport (`core_ext/range`).

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Range core extensions from ActiveSupport (`core_ext/range`). | Menyediakan API Rust untuk kebutuhan modul `range_ext` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `range_ext`. | `active_support_rs::range_ext` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use covers_range::{covers_range, covers_range_inclusive};`
- `pub use overlaps::{overlaps, overlaps_inclusive};`
- `pub use range_ext_trait::RangeExt;`
- `pub use sole_error::SoleItemExpectedError;`
- `pub use to_fs::{to_fs_range, to_fs_range_inclusive};`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let r = 1..5;
    println!("{}", r.overlaps(&(3..8)));
}
```

## Referensi uji

- `tests/range/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
