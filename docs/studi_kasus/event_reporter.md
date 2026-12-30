# Studi kasus: `event_reporter`

Modul ini adalah port Rust dari fitur ActiveSupport `event_reporter`.

**Ringkasan:** `ActiveSupport::EventReporter` structured event hub port.

## API utama

- `pub use event_reporter_struct:: { ... }`

## Contoh penggunaan

```rust
use active_support::event_reporter::EventReporter;

fn main() {
    let reporter = EventReporter::new();
    let _ = reporter;
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
