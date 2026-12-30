# Studi kasus: `array_inquirer`

Modul ini adalah port Rust dari fitur ActiveSupport `array_inquirer`.

**Ringkasan:** `ActiveSupport::ArrayInquirer` port.

## API utama

- `pub use array_inquirer_struct::ArrayInquirer;`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    let ai = vec!["ruby", "rust"].inquiry();
    println!("{}", ai.is("ruby")); // true
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
