# Studi kasus: `duration`

Modul ini adalah port Rust dari fitur ActiveSupport `duration`.

**Ringkasan:** Structured `ActiveSupport::Duration` with calendar parts and ISO 8601 formatting.

## API utama

- `pub use active_duration::ActiveDuration;`
- `pub use constants::{`
- `pub use iso8601::to_iso8601;`
- `pub use iso8601_parser::{ISO8601ParseError, parse_iso8601};`

## Contoh penggunaan

```rust
use active_support_rs::duration::ActiveDuration;

fn main() {
    let d = ActiveDuration::days(2);
    println!("{}", d.iso8601());

    let negative = ActiveDuration::days(-2);
    assert_eq!(negative.iso8601(), "-P2D");
}
```

## Referensi uji

- `tests/runtime/main.rs`
- `tests/core_modules/main.rs`

## Catatan

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `ActiveDuration` menyimpan bagian kalender dan mendukung parse serta serialisasi ISO 8601. | Menjaga komponen tahun/bulan/hari sambil menyediakan konversi ke detik dan Chrono. | Pengguna yang menghitung rentang kalender atau durasi. | Saat membentuk, membaca, atau menulis durasi kalender. | `active_support_rs::duration`; API utamanya `ActiveDuration`, `parse_iso8601`, dan `to_iso8601`. | Parser menolak unit duplikat, urutan terbalik, dan overflow; komponen negatif memakai tanda global. Campuran tanda diratakan menjadi detik total karena ISO 8601 tidak mendukung tanda per komponen. Aritmetika menjepit nilai di luar rentang. |
| Pengujian paritas membandingkan perilaku dengan Rails. | Membantu melihat perbedaan port pada perilaku yang memang ditiru. | Kontributor. | Saat mengubah parser atau serializer. | `tests/runtime/main.rs`, `tests/core_modules/main.rs`, dan tes parity. | Jalankan `cargo test --test parity -- --ignored`. |
