#![cfg(feature = "crypto")]
use active_support::message_verifier::MessageVerifier;
use serde_json::json;

#[test]
fn verifier_roundtrip_bytes() {
    let v = MessageVerifier::new("secret");
    let signed = v.generate(b"hello");
    assert_eq!(v.verify(&signed).unwrap(), b"hello");
}

#[test]
fn verifier_roundtrip_str() {
    let v = MessageVerifier::new("secret");
    let signed = v.generate_str("hello");
    assert_eq!(v.verify_str(&signed).unwrap(), "hello");
}

#[test]
fn verifier_roundtrip_json() {
    let v = MessageVerifier::new("secret");
    let value = json!({"user": 1});
    let signed = v.generate_json(&value).unwrap();
    assert_eq!(v.verify_json(&signed).unwrap(), value);
}

#[test]
fn verifier_rejects_tampering() {
    let v = MessageVerifier::new("secret");
    let mut signed = v.generate_str("hello");
    signed.push('x');
    assert!(v.verify(&signed).is_err());
}

#[test]
fn verifier_rejects_wrong_secret() {
    let v1 = MessageVerifier::new("secret");
    let v2 = MessageVerifier::new("other");
    let signed = v1.generate_str("hello");
    assert!(v2.verify(&signed).is_err());
}
