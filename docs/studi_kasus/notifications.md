# Studi kasus: `notifications`

Modul ini adalah port Rust dari fitur ActiveSupport `notifications`.

**Ringkasan:** `ActiveSupport::Notifications` pub/sub instrumentation port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::Notifications` pub/sub instrumentation port. | Menyediakan API Rust untuk kebutuhan modul `notifications` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `notifications`. | `active_support_rs::notifications` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use event::Event;`
- `pub use notifications_struct::{Notifications, SubscriptionId};`

## Contoh penggunaan

```rust
use active_support_rs::notifications::Notifications;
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

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
