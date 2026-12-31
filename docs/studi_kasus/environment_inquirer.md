# Studi kasus: `environment_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `environment_inquirer`.

**Ringkasan:** `ActiveSupport::EnvironmentInquirer` port.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveSupport::EnvironmentInquirer` port. | Menyediakan API Rust untuk kebutuhan modul `environment_inquirer` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `environment_inquirer`. | `active_support_rs::environment_inquirer` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use environment_inquirer_struct::EnvironmentInquirer;`

## Contoh penggunaan

```rust
use active_support_rs::environment_inquirer::EnvironmentInquirer;

fn main() {
    let env = EnvironmentInquirer::new("production").unwrap();
    println!("{}", env.is_production()); // true
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
