# Studi kasus: `hash_with_indifferent_access`

Modul ini adalah port Rust dari fitur ActiveSupport `hash_with_indifferent_access`.

**Ringkasan:** `ActiveSupport::HashWithIndifferentAccess` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::HashWithIndifferentAccess` port. | Menyediakan API Rust untuk kebutuhan modul `hash_with_indifferent_access` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `hash_with_indifferent_access`. | `active_support_rs::hash_with_indifferent_access` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use hash_with_indifferent_access_struct::HashWithIndifferentAccess;`

## Contoh penggunaan

```rust
use active_support_rs::hash_with_indifferent_access::HashWithIndifferentAccess;

fn main() {
    let mut h = HashWithIndifferentAccess::new();
    h.insert("key", 1);
    println!("{:?}", h.get("key"));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
