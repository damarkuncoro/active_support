#![no_main]

use active_support::MessageEncryptor;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(encrypted) = std::str::from_utf8(data) {
        let encryptor = MessageEncryptor::from_key([0; 32]);
        let _ = encryptor.decrypt(encrypted);
        let _ = encryptor.decrypt_json(encrypted);
    }
});
