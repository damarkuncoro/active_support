# Studi kasus: `event_reporter`

Modul ini adalah port Rust dari fitur ActiveSupport `event_reporter`.

**Ringkasan:** `ActiveSupport::EventReporter` structured event hub port.

## API utama

- `pub use event_reporter_struct::{EventRecord, EventReporter, EventSubscriptionId};`

## Contoh penggunaan

```rust
use active_support::event_reporter::EventReporter;
use serde_json::json;

fn main() {
    let reporter = EventReporter::new();
    let _id = reporter.subscribe(|e| println!("{}", e.name));
    reporter.notify("started", json!("ok"));
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
