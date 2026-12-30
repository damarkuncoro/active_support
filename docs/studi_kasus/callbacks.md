# Studi kasus: `callbacks`

Modul ini adalah port Rust dari fitur ActiveSupport `callbacks`.

**Ringkasan:** Lifecycle callback chain mirroring `ActiveSupport::Callbacks`.

## API utama

- `pub use callback_chain::CallbackChain;`

## Contoh penggunaan

```rust
use active_support::callbacks::CallbackChain;

fn main() {
    let chain = CallbackChain::<i32>::new();
    let _ = chain;
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
