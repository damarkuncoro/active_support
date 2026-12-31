# Studi kasus: `callbacks`

Modul ini adalah port Rust dari fitur ActiveSupport `callbacks`.

**Ringkasan:** Lifecycle callback chain mirroring `ActiveSupport::Callbacks`.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Lifecycle callback chain mirroring `ActiveSupport::Callbacks`. | Menyediakan API Rust untuk kebutuhan modul `callbacks` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `callbacks`. | `active_support_rs::callbacks` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use callback_chain::CallbackChain;`

## Contoh penggunaan

```rust
use active_support_rs::callbacks::CallbackChain;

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

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
