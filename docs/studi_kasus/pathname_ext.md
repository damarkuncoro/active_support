# Studi kasus: `pathname_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `pathname_ext`.

**Ringkasan:** Pathname core extensions from ActiveSupport (`core_ext/pathname`).

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Pathname core extensions from ActiveSupport (`core_ext/pathname`). | Menyediakan API Rust untuk kebutuhan modul `pathname_ext` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `pathname_ext`. | `active_support_rs::pathname_ext` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use existence::existence;`
- `pub use pathname_ext_trait::PathnameExt;`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;
use std::path::Path;

fn main() {
    let p = Path::new("src/lib.rs");
    println!("{}", p.existence().is_some());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
