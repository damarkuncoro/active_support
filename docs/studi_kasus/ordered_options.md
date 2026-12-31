# Studi kasus: `ordered_options`

Modul ini adalah port Rust dari fitur ActiveSupport `ordered_options`.

**Ringkasan:** `ActiveSupport::OrderedOptions` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::OrderedOptions` port. | Menyediakan API Rust untuk kebutuhan modul `ordered_options` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `ordered_options`. | `active_support_rs::ordered_options` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use inheritable_options::InheritableOptions;`
- `pub use ordered_options_struct::OrderedOptions;`

## Contoh penggunaan

```rust
use active_support_rs::ordered_options::OrderedOptions;

fn main() {
    let mut opts = OrderedOptions::new();
    opts.set("verbose", true);
    println!("{:?}", opts.get("verbose"));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
