# Studi kasus: `time_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `time_ext`.

**Ringkasan:** Time/Date core extensions from ActiveSupport.

## API utama

- `pub use date_ext_trait::DateExt;`
- `pub use time_ext_trait::TimeExt;`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let t = "2026-01-01".parse::<chrono::NaiveDate>().unwrap();
    println!("{:?}", t.beginning_of_month());
}
```

## Referensi uji


- `tests/` (cari nama modul)

## Catatan

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| `DateExt` dan `TimeExt` menyediakan operasi kalender untuk `NaiveDate` dan `DateTime<Utc>`. | Memudahkan awal/akhir periode serta perpindahan hari, minggu, bulan, dan tahun. | Pengguna crate yang mengolah tanggal dan waktu UTC. | Saat menentukan batas kalender atau menggeser tanggal/waktu. | `active_support_rs::time_ext`, diimpor melalui `active_support_rs::prelude::*`. | Operasi yang keluar dari rentang Chrono mengembalikan nilai asal alih-alih panic. |
| Uji parity membandingkan hasil dengan Rails. | Memeriksa kompatibilitas port untuk perilaku yang ditiru. | Kontributor. | Setelah perubahan implementasi kalender. | Tes parity di `tests/`. | Jalankan `cargo test --test parity -- --ignored`. |
