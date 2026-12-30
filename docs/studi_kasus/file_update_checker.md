# Studi kasus: `file_update_checker`

Modul ini adalah port Rust dari fitur ActiveSupport `file_update_checker`.

**Ringkasan:** `ActiveSupport::FileUpdateChecker` port.

## API utama

- `pub use file_update_checker_struct::FileUpdateChecker;`

## Contoh penggunaan

```rust
use active_support::file_update_checker::FileUpdateChecker;

fn main() {
    let checker = FileUpdateChecker::new(vec![std::path::PathBuf::from("src")]);
    println!("{}", checker.is_updated());
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
