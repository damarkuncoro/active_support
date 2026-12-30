# Studi kasus: `str_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `str_ext`.

**Ringkasan:** String core extensions from ActiveSupport.

## API utama

- `pub use at::at;`
- `pub use exclude::exclude;`
- `pub use first::first;`
- `pub use from::from;`
- `pub use indent::indent_with;`
- `pub use inquiry::inquiry;`
- `pub use last::last;`
- `pub use remove::remove;`
- `pub use squish::squish;`
- `pub use str_ext_trait::StrExt;`
- `pub use strip_heredoc::strip_heredoc;`
- `pub use to::to;`
- `pub use truncate::truncate_with_omission;`
- `pub use truncate_bytes::truncate_bytes;`
- `pub use truncate_words::truncate_words_with_omission;`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", "Hello world".truncate(8)); // Hello...
    println!("{}", "foo  bar".squish());       // foo bar
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
