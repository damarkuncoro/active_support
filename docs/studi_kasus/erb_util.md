# Studi kasus: `erb_util`

Modul ini adalah port Rust dari fitur ActiveSupport `erb_util`.

**Ringkasan:** Helper untuk escape HTML dan JSON. Berguna saat menampilkan teks ke HTML atau menyisipkan data ke script tag.

## API utama

- `pub use html_escape::{h, html_escape, html_escape_once};`
- `pub use json_escape::{j, json_escape};`

## Contoh penggunaan

```rust
use active_support::erb_util;

fn main() {
    println!("{}", erb_util::html_escape("<b>&</b>"));
    println!("{}", erb_util::json_escape("\"</script>\""));
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
