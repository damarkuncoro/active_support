# Panduan penggunaan `active_support`

## 1. Tambahkan crate

Tambahkan ke `Cargo.toml`:

```toml
[dependencies]
active_support = { path = "." }
```

## 2. Bawa trait ke scope

```rust
use active_support::prelude::*;
```

Atau impor trait tertentu:

```rust
use active_support::StrExt;
use active_support::Inflector;
```

## 3. Contoh dasar

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", "post".pluralize());          // posts
    println!("{}", "foo_bar".camelize());        // FooBar
    println!("{}", "Hello world".truncate(8));   // Hello...
    println!("{}", 1234.5_f64.to_s());          // lihat NumericExt
}
```

## 4. Menjalankan uji

```bash
cargo test
cargo test --test parity -- --ignored
cargo clippy
```

## 5. Studi kasus

Lihat folder `docs/studi_kasus/` untuk contoh per modul. Setiap berkas merujuk ke uji di `tests/<modul>/main.rs`.