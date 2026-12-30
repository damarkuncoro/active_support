# Studi kasus: `error_reporter`

Modul ini adalah port Rust dari fitur ActiveSupport `error_reporter`.

**Ringkasan:** `ActiveSupport::ErrorReporter` port.

## API utama

- `pub use error_reporter_struct::{`

## Contoh penggunaan

```rust
use active_support::error_reporter::{ErrorReporter, ErrorSeverity};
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

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
