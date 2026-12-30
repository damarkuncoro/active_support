# Studi kasus: `rescuable`

Modul ini adalah port Rust dari fitur ActiveSupport `rescuable`.

**Ringkasan:** Registry handler error. Handler terbaru yang cocok akan dipakai lebih dulu.

## API utama

- `pub use rescuable_struct::Rescuable;`

## Contoh penggunaan

```rust
use active_support::rescuable::Rescuable;

fn main() {
    let mut r: Rescuable<&str, String> = Rescuable::new();
    r.rescue_from(|e: &&str| *e == "boom", |_e| "handled".to_string());
    println!("{:?}", r.rescue_with_handler(&"boom"));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
