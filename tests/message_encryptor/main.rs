#![cfg(feature = "crypto")]
use active_support::message_encryptor::MessageEncryptor;
use serde_json::json;

#[test]
fn encryptor_roundtrip_bytes() {
    let e = MessageEncryptor::new("secret");
    let encrypted = e.encrypt(b"hello").unwrap();
    assert_eq!(e.decrypt(&encrypted).unwrap(), b"hello");
}

#[test]
fn encryptor_roundtrip_str() {
    let e = MessageEncryptor::new("secret");
    let encrypted = e.encrypt_str("hello").unwrap();
    assert_eq!(e.decrypt_str(&encrypted).unwrap(), "hello");
}

#[test]
fn encryptor_roundtrip_json() {
    let e = MessageEncryptor::new("secret");
    let value = json!({"user": 1});
    let encrypted = e.encrypt_json(&value).unwrap();
    assert_eq!(e.decrypt_json(&encrypted).unwrap(), value);
}

#[test]
fn encryptor_rejects_tampering() {
    let e = MessageEncryptor::new("secret");
    let mut encrypted = e.encrypt_str("hello").unwrap();
    encrypted.push('x');
    assert!(e.decrypt(&encrypted).is_err());
}

#[test]
fn encryptor_rejects_wrong_secret() {
    let e1 = MessageEncryptor::new("secret");
    let e2 = MessageEncryptor::new("other");
    let encrypted = e1.encrypt_str("hello").unwrap();
    assert!(e2.decrypt(&encrypted).is_err());
}
