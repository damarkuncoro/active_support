# Studi kasus: `array_ext`

Modul ini adalah port Rust dari fitur ActiveSupport `array_ext`.

**Ringkasan:** Array core extensions from ActiveSupport.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Array core extensions from ActiveSupport. | Menyediakan API Rust untuk kebutuhan modul `array_ext` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `array_ext`. | `active_support_rs::array_ext` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub use array_ext_trait::ArrayExt;`
- `pub use compact_blank::compact_blank;`
- `pub use extract::extract;`
- `pub use fifth::fifth;`
- `pub use forty_two::forty_two;`
- `pub use fourth::fourth;`
- `pub use from::from;`
- `pub use in_groups::in_groups;`
- `pub use in_groups_of::in_groups_of;`
- `pub use including::including;`
- `pub use inquiry::inquiry;`
- `pub use many::many;`
- `pub use second::second;`
- `pub use second_to_last::second_to_last;`
- `pub use sole::sole;`
- `pub use split::split;`
- `pub use third::third;`
- `pub use third_to_last::third_to_last;`
- `pub use to::to;`
- `pub use to_sentence::to_sentence;`
- `pub use without::without;`
- `pub use wrap::wrap;`

## Contoh penggunaan

```rust
use active_support_rs::prelude::*;

fn main() {
    let v = vec![1, 2, 3, 4];
    println!("{:?}", v.second());          // Some(2)
    println!("{:?}", v.without(&[2]));     // [1, 3, 4]
}
```

## Referensi uji

- `tests/utilities/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
