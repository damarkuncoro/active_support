# Studi kasus: `string_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `string_inquirer`.

**Ringkasan:** `ActiveSupport::StringInquirer` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::StringInquirer` port. | Menyediakan API Rust untuk kebutuhan modul `string_inquirer` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `string_inquirer`. | `active_support_rs::string_inquirer` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use string_inquirer_struct::StringInquirer;`

## Contoh penggunaan

```rust
use active_support_rs::string_inquirer::StringInquirer;

fn main() {
    let s = StringInquirer::new("production");
    println!("{}", s.is("production")); // true
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
