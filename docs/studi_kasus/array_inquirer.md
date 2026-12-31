# Studi kasus: `array_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `array_inquirer`.

**Ringkasan:** `ActiveSupport::ArrayInquirer` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::ArrayInquirer` port. | Menyediakan API Rust untuk kebutuhan modul `array_inquirer` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `array_inquirer`. | `active_support_rs::array_inquirer` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use array_inquirer_struct::ArrayInquirer;`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let ai = vec!["ruby", "rust"].inquiry();
    println!("{}", ai.is("ruby")); // true
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
