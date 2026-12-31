# Studi kasus: `backtrace_cleaner`

Modul ini adalah port Rust dari fitur ActiveSupport `backtrace_cleaner`.

**Ringkasan:** `ActiveSupport::BacktraceCleaner` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::BacktraceCleaner` port. | Menyediakan API Rust untuk kebutuhan modul `backtrace_cleaner` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `backtrace_cleaner`. | `active_support_rs::backtrace_cleaner` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use backtrace_cleaner_struct::BacktraceCleaner;`

## Contoh penggunaan

```rust
use active_support_rs::backtrace_cleaner::BacktraceCleaner;

fn main() {
    let cleaner = BacktraceCleaner::new();
    let bt = ["app/main.rs:1"];
    println!("{:?}", cleaner.clean(&bt));
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
