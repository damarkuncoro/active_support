# Studi kasus: `duration`

Modul ini adalah port Rust dari fitur ActiveSupport `duration`.

**Ringkasan:** Structured `ActiveSupport::Duration` with calendar parts and ISO 8601 formatting.

## API utama

- `pub use active_duration::ActiveDuration;`
- `pub use constants::{`
- `pub use iso8601::to_iso8601;`
- `pub use iso8601_parser::{ISO8601ParseError, parse_iso8601};`

## Contoh penggunaan

```rust
use active_support::duration::ActiveDuration;

fn main() {
    let d = ActiveDuration::days(2);
    println!("{}", d.iso8601());
}
```

## Referensi uji

- `tests/runtime/main.rs`
- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
