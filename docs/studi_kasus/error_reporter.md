# Studi kasus: `error_reporter`

Modul ini adalah port Rust dari fitur ActiveSupport `error_reporter`.

**Ringkasan:** `ActiveSupport::ErrorReporter` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::ErrorReporter` port. | Menyediakan API Rust untuk kebutuhan modul `error_reporter` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `error_reporter`. | `active_support_rs::error_reporter` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use error_reporter_struct::{`

## Contoh penggunaan

```rust
use active_support_rs::error_reporter::{ErrorReporter, ErrorSeverity};
use serde_json::json;

fn main() {
    let reporter = ErrorReporter::new();
    let _id = reporter.subscribe(|r| println!("{} ({:?})", r.message, r.severity));
    reporter.report("boom", false, ErrorSeverity::Error, json!({}), "app");
}
```

## Referensi uji

- `tests/runtime/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
