# Studi kasus: `backtrace_cleaner`

Modul ini adalah port Rust dari fitur ActiveSupport `backtrace_cleaner`.

**Ringkasan:** `ActiveSupport::BacktraceCleaner` port.

## API utama

- `pub use backtrace_cleaner_struct::BacktraceCleaner;`

## Contoh penggunaan

```rust
use active_support::backtrace_cleaner::BacktraceCleaner;

fn main() {
    let cleaner = BacktraceCleaner::new();
    let bt = ["app/main.rs:1"];
    println!("{:?}", cleaner.clean(&bt));
}
```

## Referensi uji

- `tests/core_modules/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
