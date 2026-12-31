# Studi kasus: `object_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `object_ext`.

**Ringkasan:** Object-level helpers from ActiveSupport (`blank?`/`present?` live in `blank`).

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Object-level helpers from ActiveSupport (`blank?`/`present?` live in `blank`). | Menyediakan API Rust untuk kebutuhan modul `object_ext` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `object_ext`. | `active_support_rs::object_ext` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use is_in::is_in;`
- `pub use object_ext_trait::ObjectExt;`
- `pub use presence_cloned::presence_cloned;`
- `pub use presence_in::presence_in;`
- `pub use to_query::{to_query, to_query_with_namespace};`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let x: Option<i32> = Some(1);
    println!("{:?}", x.presence());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
