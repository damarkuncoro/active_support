# Studi kasus: `message_verifier`

Modul ini adalah port Rust dari fitur ActiveSupport `message_verifier`.

**Ringkasan:** Menandatangani dan memverifikasi payload dengan HMAC-SHA256.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menandatangani dan memverifikasi payload dengan HMAC-SHA256. | Menyediakan API Rust untuk kebutuhan modul `message_verifier` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `message_verifier`. | `active_support_rs::message_verifier` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub struct MessageVerifier { ... }`
- `pub fn new(secret: impl AsRef<[u8]>) -> Self`
- `pub fn generate(&self, message: &[u8]) -> String`
- `pub fn generate_str(&self, message: &str) -> String`
- `pub fn generate_json(&self, value: &serde_json::Value) -> Result<String, MessageError>`
- `pub fn verify(&self, signed: &str) -> Result<Vec<u8>, MessageError>`
- `pub fn verify_str(&self, signed: &str) -> Result<String, MessageError>`
- `pub fn verify_json(&self, signed: &str) -> Result<serde_json::Value, MessageError>`

## Contoh penggunaan

```rust
use active_support_rs::message_verifier::MessageVerifier;

fn main() {
    let v = MessageVerifier::new("secret");
    let signed = v.generate_str("hello");
    println!("{}", v.verify_str(&signed).unwrap()); // hello
}
```

## Referensi uji

- `tests/message_verifier/main.rs`

## Catatan

- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
