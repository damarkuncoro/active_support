# Studi kasus: `event_reporter`

Modul ini adalah port Rust dari fitur ActiveSupport `event_reporter`.

**Ringkasan:** `ActiveSupport::EventReporter` structured event hub port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::EventReporter` structured event hub port. | Menyediakan API Rust untuk kebutuhan modul `event_reporter` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `event_reporter`. | `active_support_rs::event_reporter` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use event_reporter_struct::{EventRecord, EventReporter, EventSubscriptionId};`

## Contoh penggunaan

```rust
use active_support_rs::event_reporter::EventReporter;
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

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
