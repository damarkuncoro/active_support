# Studi kasus: `benchmark`

Modul ini adalah port Rust dari fitur ActiveSupport `benchmark`.

**Ringkasan:** Benchmarking helpers mirroring `ActiveSupport::Benchmark`.

## API utama

- `pub use realtime:: { ... }`

## Contoh penggunaan

```rust
use active_support::benchmark;

fn main() {
    let ms = benchmark::realtime_ms(|| 2 + 2);
    println!("{} ms", ms);
}
```

## Referensi uji

- `tests/ (cari nama modul)`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
