# Studi kasus: `execution_context`

Modul ini adalah port Rust dari fitur ActiveSupport `execution_context`.

**Ringkasan:** `ActiveSupport::ExecutionContext` port.

## API utama

- `pub use execution_context_struct::ExecutionContext;`

## Contoh penggunaan

```rust
use active_support::execution_context::ExecutionContext;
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

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
