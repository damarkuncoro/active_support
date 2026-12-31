# Studi kasus: `enumerable_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `enumerable_ext`.

**Ringkasan:** Enumerable core extensions from ActiveSupport.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Enumerable core extensions from ActiveSupport. | Menyediakan API Rust untuk kebutuhan modul `enumerable_ext` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `enumerable_ext`. | `active_support_rs::enumerable_ext` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use enumerable_ext_trait::EnumerableExt;`
- `pub use exclude::exclude;`
- `pub use group_by::group_by;`
- `pub use in_order_of::in_order_of;`
- `pub use index_by::index_by;`
- `pub use index_with::index_with;`
- `pub use many::many_with;`
- `pub use maximum::maximum;`
- `pub use minimum::minimum;`
- `pub use pick::pick;`
- `pub use pluck::pluck;`
- `pub use sum::sum;`
- `pub use tally::tally;`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let v = vec![1, 2, 3, 4];
    println!("{:?}", v.many()); // true
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
