# Dokumentasi `active_support_rs`

Folder ini berisi panduan penggunaan dan studi kasus.

- [Panduan penggunaan](./PANDUAN_PENGGUNAAN.md)
- [Studi kasus per modul](./studi_kasus/README.md)
- Referensi Rails: `docs/referensi/activesupport`

## Contoh singkat

```rust
use active_support_rs::prelude::*;

fn main() {
    println!("{}", "post".pluralize());
    println!("{}", "hello world".truncate(8));
}
```