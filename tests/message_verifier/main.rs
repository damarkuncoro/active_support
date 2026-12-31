#![cfg(feature = "crypto")]

use active_support_rs::MessageVerifier;

#[test]
fn verifier_roundtrip_str() {
    let verifier = MessageVerifier::new("secret_key");
    let original = "signed_message_content";

    let signed = verifier.generate_str(original);
    assert!(verifier.verify_str(&signed).is_ok());

    let verified = verifier.verify_str(&signed).unwrap();
    assert_eq!(verified, original);
}

#[test]
fn verifier_roundtrip_bytes() {
    let verifier = MessageVerifier::new("secret_key");
    let original = b"raw bytes payload";

    let signed = verifier.generate(original);
    let verified = verifier.verify(&signed).unwrap();
    assert_eq!(verified, original);
}

#[test]
fn verifier_roundtrip_json() {
    let verifier = MessageVerifier::new("secret_key");
    let original = serde_json::json!({"action": "delete", "id": 99});

    let signed = verifier.generate_json(&original).unwrap();
    let verified: serde_json::Value = verifier.verify_json(&signed).unwrap();
    assert_eq!(verified, original);
}

#[test]
fn verifier_rejects_wrong_secret() {
    let v1 = MessageVerifier::new("key_one");
    let v2 = MessageVerifier::new("key_two");

    let signed = v1.generate_str("hello");
    assert!(v2.verify_str(&signed).is_err());
}

#[test]
fn verifier_rejects_tampering() {
    let v = MessageVerifier::new("key");
    let mut signed = v.generate_str("hello");

    signed.push_str("tampered");
    assert!(v.verify_str(&signed).is_err());
}
