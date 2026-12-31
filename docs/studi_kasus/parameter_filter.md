# Studi kasus: `parameter_filter`

Modul ini adalah port Rust dari fitur ActiveSupport `parameter_filter`.

**Ringkasan:** `ActiveSupport::ParameterFilter` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::ParameterFilter` port. | Menyediakan API Rust untuk kebutuhan modul `parameter_filter` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `parameter_filter`. | `active_support_rs::parameter_filter` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use parameter_filter_struct::{FILTERED, ParameterFilter};`

## Contoh penggunaan

```rust
use active_support_rs::parameter_filter::ParameterFilter;

fn main() {
    let filter = ParameterFilter::new(vec!["password".to_string()]);
    println!("{:?}", filter);
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
