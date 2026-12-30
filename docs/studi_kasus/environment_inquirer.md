# Studi kasus: `environment_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `environment_inquirer`.

**Ringkasan:** `ActiveSupport::EnvironmentInquirer` port.

## API utama

- `pub use environment_inquirer_struct::EnvironmentInquirer;`

## Contoh penggunaan

```rust
use active_support::environment_inquirer::EnvironmentInquirer;

fn main() {
    let env = EnvironmentInquirer::new("production").unwrap();
    println!("{}", env.is_production()); // true
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
