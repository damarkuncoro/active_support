# Studi kasus: `notifications`

Modul ini adalah port Rust dari fitur ActiveSupport `notifications`.

**Ringkasan:** `ActiveSupport::Notifications` pub/sub instrumentation port.

## API utama

- `pub use event::Event;`
- `pub use notifications_struct:: { ... }`

## Contoh penggunaan

```rust
use active_support::notifications::Notifications;

fn main() {
    let n = Notifications::new();
    let _ = n;
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
