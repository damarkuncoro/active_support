# Studi kasus: `deprecation`

Modul ini adalah port Rust dari fitur ActiveSupport `deprecation`.

**Ringkasan:** `ActiveSupport::Deprecation` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::Deprecation` port. | Menyediakan API Rust untuk kebutuhan modul `deprecation` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `deprecation`. | `active_support_rs::deprecation` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use deprecation_struct::Deprecation;`

## Contoh penggunaan

```rust
use active_support_rs::deprecation::Deprecation;

fn main() {
    let d = Deprecation::new("2.0", "active_support");
    let msg = d.warn("old_api is deprecated");
    println!("{}", msg);
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
