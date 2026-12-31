# Studi kasus: `file_atomic`

Modul ini adalah port Rust dari fitur ActiveSupport `file_atomic`.

**Ringkasan:** Atomic file write helper from `core_ext/file/atomic.rb`.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Atomic file write helper from `core_ext/file/atomic.rb`. | Menyediakan API Rust untuk kebutuhan modul `file_atomic` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `file_atomic`. | `active_support_rs::file_atomic` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use atomic_write::atomic_write;`

## Contoh penggunaan

```rust
use active_support_rs::file_atomic;

fn main() {
    file_atomic::atomic_write("tmp.txt", b"hello").unwrap();
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
