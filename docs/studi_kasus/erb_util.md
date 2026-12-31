# Studi kasus: `erb_util`

Modul ini adalah port Rust dari fitur ActiveSupport `erb_util`.

**Ringkasan:** Helper untuk escape HTML dan JSON. Berguna saat menampilkan teks ke HTML atau menyisipkan data ke script tag.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Helper untuk escape HTML dan JSON. Berguna saat menampilkan teks ke HTML atau menyisipkan data ke script tag. | Menyediakan API Rust untuk kebutuhan modul `erb_util` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `erb_util`. | `active_support_rs::erb_util` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use html_escape::{h, html_escape, html_escape_once};`
- `pub use json_escape::{j, json_escape};`

## Contoh penggunaan

```rust
use active_support_rs::erb_util;

fn main() {
    println!("{}", erb_util::html_escape("<b>&</b>"));
    println!("{}", erb_util::json_escape("\"</script>\""));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
