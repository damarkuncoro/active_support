# Studi kasus: `execution_context`

Modul ini adalah port Rust dari fitur ActiveSupport `execution_context`.

**Ringkasan:** `ActiveSupport::ExecutionContext` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::ExecutionContext` port. | Menyediakan API Rust untuk kebutuhan modul `execution_context` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `execution_context`. | `active_support_rs::execution_context` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use execution_context_struct::ExecutionContext;`

## Contoh penggunaan

```rust
use active_support_rs::execution_context::ExecutionContext;
use serde_json::json;

fn main() {
    let ctx = ExecutionContext::new();
    ctx.set("request_id", json!("abc"));
    println!("{:?}", ctx.get("request_id")); // Some("abc")
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
