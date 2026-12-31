# Studi kasus: `file_update_checker`

Modul ini adalah port Rust dari fitur ActiveSupport `file_update_checker`.

**Ringkasan:** `ActiveSupport::FileUpdateChecker` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::FileUpdateChecker` port. | Menyediakan API Rust untuk kebutuhan modul `file_update_checker` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `file_update_checker`. | `active_support_rs::file_update_checker` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use file_update_checker_struct::FileUpdateChecker;`

## Contoh penggunaan

```rust
use active_support_rs::file_update_checker::FileUpdateChecker;

fn main() {
    let checker = FileUpdateChecker::new(vec![std::path::PathBuf::from("src")]);
    println!("{}", checker.is_updated());
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
