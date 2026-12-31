# Studi kasus: `blank`

Modul ini adalah port Rust dari fitur ActiveSupport `blank`.

**Ringkasan:** `blank?`, `present?` and `presence` from ActiveSupport.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `blank?`, `present?` and `presence` from ActiveSupport. | Menyediakan API Rust untuk kebutuhan modul `blank` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `blank`. | `active_support_rs::blank` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use blank_trait::{Blank, Present};`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    println!("{}", "   ".is_blank());      // true
    println!("{:?}", "x".presence());   // Some("x")
}
```

## Referensi uji

- `tests/array/main.rs`
- `tests/blank/main.rs`
- `tests/utilities/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
