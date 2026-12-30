# Studi kasus: `hash_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `hash_ext`.

**Ringkasan:** Hash core extensions from ActiveSupport.

## API utama

- `pub use serde_json::Value;`
- `pub use assert_valid_keys::assert_valid_keys;`
- `pub use compact::compact;`
- `pub use compact_blank::compact_blank;`
- `pub use deep_merge::deep_merge;`
- `pub use deep_merge_with::deep_merge_with;`
- `pub use deep_transform_keys::deep_transform_keys;`
- `pub use deep_transform_values::deep_transform_values;`
- `pub use except::except;`
- `pub use hash_ext_trait::HashExt;`
- `pub use hash_option_ext_trait::HashOptionExt;`
- `pub use merge::merge;`
- `pub use reverse_merge::reverse_merge;`
- `pub use slice::slice;`
- `pub use stringify_keys::stringify_keys;`
- `pub use transform_keys::transform_keys;`
- `pub use transform_values::transform_values;`

## Contoh penggunaan

```rust
use active_support::prelude::*;
use serde_json::json;

fn main() {
    let a = json!({"x": 1});
    let b = json!({"y": 2});
    let m = active_support::hash_ext::deep_merge(&a, &b);
    println!("{}", m);
}
```

## Referensi uji

- `tests/hash/main.rs`
- `tests/utilities/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
