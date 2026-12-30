# Studi kasus: `inflections`

Modul ini adalah port Rust dari fitur ActiveSupport `inflections`.

**Ringkasan:** Inflections ported from ActiveSupport.

## API utama

- `pub use camelize::camelize;`
- `pub use classify::classify;`
- `pub use dasherize::dasherize;`
- `pub use deconstantize::deconstantize;`
- `pub use demodulize::demodulize;`
- `pub use foreign_key::foreign_key;`
- `pub use humanize::humanize;`
- `pub use inflector_trait::Inflector;`
- `pub use ordinal::ordinal;`
- `pub use ordinalize::ordinalize;`
- `pub use parameterize::parameterize;`
- `pub use pluralize::pluralize;`
- `pub use singularize::singularize;`
- `pub use tableize::tableize;`
- `pub use titleize::titleize;`
- `pub use transliterate::transliterate;`
- `pub use underscore::underscore;`
- `pub use downcase_first::downcase_first;`
- `pub use upcase_first::upcase_first;`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", "post".pluralize());   // posts
    println!("{}", "foo_bar".camelize()); // FooBar
}
```

## Referensi uji

- `tests/str/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
