# Studi kasus: `lazy_load_hooks`

Modul ini adalah port Rust dari fitur ActiveSupport `lazy_load_hooks`.

**Ringkasan:** `ActiveSupport::LazyLoadHooks` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::LazyLoadHooks` port. | Menyediakan API Rust untuk kebutuhan modul `lazy_load_hooks` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `lazy_load_hooks`. | `active_support_rs::lazy_load_hooks` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use lazy_load_hooks_struct::LazyLoadHooks;`

## Contoh penggunaan

```rust
use active_support_rs::lazy_load_hooks::LazyLoadHooks;

fn main() {
    let hooks = LazyLoadHooks::new();
    hooks.run_load_hooks("active_record", || println!("loaded"));
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
