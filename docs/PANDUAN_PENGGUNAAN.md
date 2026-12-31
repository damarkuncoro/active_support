# Panduan penggunaan `active_support_rs`

## 1. Tambahkan crate

Tambahkan ke `Cargo.toml`:

```toml
[dependencies]
active_support_rs = "0.1"
```

## 2. Bawa trait ke scope

```rust
use active_support_rs::prelude::*;
```

Atau impor trait tertentu:

```rust
use active_support_rs::StrExt;
use active_support_rs::Inflector;
```

## 3. Contoh dasar

```rust
use active_support_rs::prelude::*;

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

## 5. Example pencari bug

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Example `bug_hunt` memeriksa edge case parser durasi, angka, tanggal, range, escaping, crypto, dan cleanup subscription. | Menemukan regresi pada batas input dan kondisi gagal yang mudah luput dari contoh normal. | Kontributor dan pemelihara crate. | Sebelum meninjau perubahan yang menyentuh perilaku tersebut atau saat investigasi bug. | `examples/bug_hunt.rs`, dijalankan dari root package. | Jalankan dua konfigurasi berikut; proses keluar dengan status gagal jika ada pemeriksaan yang gagal. |

```bash
cargo run --example bug_hunt
cargo run --example bug_hunt --no-default-features
```

## 6. Studi kasus

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Studi kasus memberi contoh penggunaan API per modul. | Menunjukkan pola pemakaian yang lebih konkret daripada daftar fungsi. | Pengguna crate dan kontributor. | Saat mempelajari API atau menelusuri cakupan modul. | `docs/studi_kasus/`; referensi implementasi dan validasi ada di `src/` dan `tests/`. | Buka berkas modul yang sesuai, jalankan contoh, lalu ikuti referensi kode dan pemeriksaannya. |
