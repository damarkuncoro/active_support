# Studi kasus: `lazy_load_hooks`

Modul ini adalah port Rust dari fitur ActiveSupport `lazy_load_hooks`.

**Ringkasan:** `ActiveSupport::LazyLoadHooks` port.

## API utama

- `pub use lazy_load_hooks_struct::LazyLoadHooks;`

## Contoh penggunaan

```rust
use active_support::lazy_load_hooks::LazyLoadHooks;

fn main() {
    let hooks = LazyLoadHooks::new();
    hooks.run_load_hooks("active_record", || println!("loaded"));
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
