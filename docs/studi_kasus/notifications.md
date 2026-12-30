# Studi kasus: `notifications`

Modul ini adalah port Rust dari fitur ActiveSupport `notifications`.

**Ringkasan:** `ActiveSupport::Notifications` pub/sub instrumentation port.

## API utama

- `pub use event::Event;`
- `pub use notifications_struct::{Notifications, SubscriptionId};`

## Contoh penggunaan

```rust
use active_support::notifications::Notifications;
use serde_json::json;

fn main() {
    let n = Notifications::new();
    let _id = n.subscribe(Some("sql"), |e| println!("event: {}", e.name));
    let result = n.instrument("sql.query", json!({}), || 42);
    println!("{}", result); // 42
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
