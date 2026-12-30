#![no_main]

use active_support::MessageEncryptor;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 32 {
        return;
    }

    // Use the first 32 bytes as an exact AES-256 key. The rest is treated as an
    // encrypted message string. This exercises format parsing, base64 decoding,
    // nonce/tag length checks, AES-GCM decryption, and UTF-8/JSON decoding.
    let key: [u8; 32] = data[..32].try_into().unwrap();
    let rest = &data[32..];

    let encryptor = MessageEncryptor::from_key(key);

    if let Ok(encrypted) = std::str::from_utf8(rest) {
        let _ = encryptor.decrypt(encrypted);
        let _ = encryptor.decrypt_str(encrypted);
        let _ = encryptor.decrypt_json(encrypted);
    }
});
