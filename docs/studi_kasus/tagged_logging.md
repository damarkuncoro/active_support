# Studi kasus: `tagged_logging`

Modul ini adalah port Rust dari fitur ActiveSupport `tagged_logging`.

**Ringkasan:** `ActiveSupport::TaggedLogging::TagStack` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::TaggedLogging::TagStack` port. | Menyediakan API Rust untuk kebutuhan modul `tagged_logging` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `tagged_logging`. | `active_support_rs::tagged_logging` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use tag_stack::TagStack;`

## Contoh penggunaan

```rust
use active_support_rs::tagged_logging::TagStack;

fn main() {
    let tags = TagStack::new();
    println!("{:?}", tags);
}
```

## Referensi uji

- `tests/runtime/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
