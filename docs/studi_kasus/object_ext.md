# Studi kasus: `object_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `object_ext`.

**Ringkasan:** Object-level helpers from ActiveSupport (`blank?`/`present?` live in `blank`).

## API utama

- `pub use is_in::is_in;`
- `pub use object_ext_trait::ObjectExt;`
- `pub use presence_cloned::presence_cloned;`
- `pub use presence_in::presence_in;`
- `pub use to_query::{to_query, to_query_with_namespace};`

## Contoh penggunaan

```rust
use active_support::prelude::*;

fn main() {
    let x: Option<i32> = Some(1);
    println!("{:?}", x.presence());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
