# Studi kasus: `string_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `string_inquirer`.

**Ringkasan:** `ActiveSupport::StringInquirer` port.

## API utama

- `pub use string_inquirer_struct::StringInquirer;`

## Contoh penggunaan

```rust
use active_support::string_inquirer::StringInquirer;

fn main() {
    let s = StringInquirer::new("production");
    println!("{}", s.is("production")); // true
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
