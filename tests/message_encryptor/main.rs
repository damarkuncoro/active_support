#![cfg(feature = "crypto")]

use active_support_rs::MessageEncryptor;

#[test]
fn encryptor_roundtrip_bytes() {
    let key = [9u8; 32];
    let encryptor = MessageEncryptor::from_key(key);
    let payload = b"secret payload 123";

    let encrypted = encryptor.encrypt(payload).unwrap();
    let decrypted = encryptor.decrypt(&encrypted).unwrap();
    assert_eq!(decrypted, payload);
}

#[test]
fn encryptor_roundtrip_str() {
    let key = [42u8; 32];
    let encryptor = MessageEncryptor::from_key(key);
    let secret = "top secret string";

    let encrypted = encryptor.encrypt_str(secret).unwrap();
    let decrypted = encryptor.decrypt_str(&encrypted).unwrap();
    assert_eq!(decrypted, secret);
}

#[test]
fn encryptor_roundtrip_json() {
    let key = [7u8; 32];
    let encryptor = MessageEncryptor::from_key(key);
    let val = serde_json::json!({"user_id": 42, "role": "admin"});

    let encrypted = encryptor.encrypt_json(&val).unwrap();
    let decrypted: serde_json::Value = encryptor.decrypt_json(&encrypted).unwrap();
    assert_eq!(decrypted, val);
}

#[test]
fn encryptor_rejects_wrong_secret() {
    let key1 = [1u8; 32];
    let key2 = [2u8; 32];
    let enc1 = MessageEncryptor::from_key(key1);
    let enc2 = MessageEncryptor::from_key(key2);

    let encrypted = enc1.encrypt_str("hello").unwrap();
    assert!(enc2.decrypt_str(&encrypted).is_err());
}

#[test]
fn encryptor_rejects_tampering() {
    let key = [5u8; 32];
    let encryptor = MessageEncryptor::from_key(key);
    let mut encrypted = encryptor.encrypt_str("data").unwrap();

    // Tamper with base64 string
    if let Some(ch) = encrypted.pop() {
        let new_ch = if ch == 'A' { 'B' } else { 'A' };
        encrypted.push(new_ch);
    }
    assert!(encryptor.decrypt_str(&encrypted).is_err());
}
