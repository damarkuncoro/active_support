# Studi kasus: `message_encryptor`

Modul ini adalah port Rust dari fitur ActiveSupport `message_encryptor`.

**Ringkasan:** Mengenkripsi dan mendekripsi payload dengan AES-256-GCM.

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Mengenkripsi dan mendekripsi payload dengan AES-256-GCM. | Menyediakan API Rust untuk kebutuhan modul `message_encryptor` dalam port ActiveSupport. | Pengguna crate dan kontributor. | Saat aplikasi membutuhkan kemampuan `message_encryptor`. | `active_support_rs::message_encryptor` dan implementasi di `src/`; contoh lengkap ada di halaman ini. | Impor API yang tercantum di bawah, lalu ikuti contoh penggunaan dan referensi validasi. |

## API utama

- `pub struct MessageEncryptor { ... }`
- `pub fn new(secret: impl AsRef<[u8]>) -> Self`
- `pub fn from_key(key: [u8; 32]) -> Self`
- `pub fn encrypt(&self, plaintext: &[u8]) -> Result<String, MessageError>`
- `pub fn encrypt_str(&self, plaintext: &str) -> Result<String, MessageError>`
- `pub fn encrypt_json(&self, value: &serde_json::Value) -> Result<String, MessageError>`
- `pub fn decrypt(&self, encrypted: &str) -> Result<Vec<u8>, MessageError>`
- `pub fn decrypt_str(&self, encrypted: &str) -> Result<String, MessageError>`
- `pub fn decrypt_json(&self, encrypted: &str) -> Result<serde_json::Value, MessageError>`

## Contoh penggunaan

```rust
use active_support_rs::message_encryptor::MessageEncryptor;

fn main() {
    let e = MessageEncryptor::new("secret");
    let encrypted = e.encrypt_str("hello").unwrap();
    println!("{}", e.decrypt_str(&encrypted).unwrap()); // hello
}
```

## Referensi uji

- `tests/message_encryptor/main.rs`

## Catatan

- `MessageEncryptor::new` uses PBKDF2-HMAC-SHA256 with the default salt `b"active_support"` and 65536 iterations. Use `with_pbkdf2` to choose them.
- Bawa trait yang diperlukan ke scope dengan `use active_support_rs::prelude::*;`.
- Untuk perilaku persis Rails, jalankan uji paritas: `cargo test --test parity -- --ignored`.
