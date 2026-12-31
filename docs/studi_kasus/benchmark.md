# Studi kasus: `benchmark`

Modul ini adalah port Rust dari fitur ActiveSupport `benchmark`.

**Ringkasan:** Benchmarking helpers mirroring `ActiveSupport::Benchmark`.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Benchmarking helpers mirroring `ActiveSupport::Benchmark`. | Menyediakan API Rust untuk kebutuhan modul `benchmark` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `benchmark`. | `active_support_rs::benchmark` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use realtime::{measure, realtime, realtime_ms};`

## Contoh penggunaan

```rust
use active_support_rs::benchmark;

fn main() {
    let ms = benchmark::realtime_ms(|| 2 + 2);
    println!("{} ms", ms);
}
```

## Referensi uji

- `tests/helpers/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
