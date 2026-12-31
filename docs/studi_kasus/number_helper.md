# Studi kasus: `number_helper`

Modul ini adalah port Rust dari fitur ActiveSupport `number_helper`.

**Ringkasan:** Number formatting helpers from `ActiveSupport::NumberHelper`.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Number formatting helpers from `ActiveSupport::NumberHelper`. | Menyediakan API Rust untuk kebutuhan modul `number_helper` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `number_helper`. | `active_support_rs::number_helper` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use number_to_currency::number_to_currency;`
- `pub use number_to_delimited::number_to_delimited;`
- `pub use number_to_human::number_to_human;`
- `pub use number_to_human_size::number_to_human_size;`
- `pub use number_to_percentage::number_to_percentage;`
- `pub use number_to_phone::number_to_phone;`
- `pub use number_to_rounded::number_to_rounded;`

## Contoh penggunaan

```rust
use active_support_rs::number_helper;

fn main() {
    println!("{}", number_helper::number_to_currency(1234.5, "$", 2, ",", "."));
    println!("{}", number_helper::number_to_human_size(1234567.0, 2));
}
```

## Referensi uji

- `tests/parity/main.rs`
- `tests/number_helper/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
