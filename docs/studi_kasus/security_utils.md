# Studi kasus: `security_utils`

Modul ini adalah port Rust dari fitur ActiveSupport `security_utils`.

**Ringkasan:** Constant-time string comparison utilities from `ActiveSupport::SecurityUtils`.

## API utama

- `pub use fixed_length_secure_compare::fixed_length_secure_compare;`
- `pub use secure_compare::secure_compare;`
- `pub use secure_compare_rotator::{InvalidMatch, SecureCompareRotator};`

## Contoh penggunaan

```rust
use active_support::security_utils;

fn main() {
    println!("{}", security_utils::secure_compare("a", "a"));
}
```

## Referensi uji

- `tests/utilities/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
