# Studi kasus: `callbacks`

Modul ini adalah port Rust dari fitur ActiveSupport `callbacks`.

**Ringkasan:** Lifecycle callback chain mirroring `ActiveSupport::Callbacks`.

## API utama

- `pub use callback_chain::CallbackChain;`

## Contoh penggunaan

```rust
use active_support::callbacks::CallbackChain;

fn main() {
    let mut chain = CallbackChain::<i32>::new();
    chain.before(|x| { *x += 1; true });
    let mut target = 0;
    let result = chain.run(&mut target, |x| *x * 2);
    println!("{:?} (target={})", result, target); // Some(2) (target=1)
}
```

## Referensi uji

- `tests/runtime/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
