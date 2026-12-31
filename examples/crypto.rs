#[cfg(feature = "crypto")]
use active_support_rs::{MessageEncryptor, MessageVerifier};

#[cfg(feature = "crypto")]
fn main() {
    let verifier = MessageVerifier::new("secret");
    let signed = verifier.generate_str("hello");
    println!("signed: {}", signed);
    println!(
        "verified: {}",
        String::from_utf8(verifier.verify(&signed).unwrap()).unwrap()
    );

    let encryptor = MessageEncryptor::from_key([7u8; 32]);
    let encrypted = encryptor.encrypt_str("hello").unwrap();
    println!("encrypted: {}", encrypted);
    println!("decrypted: {}", encryptor.decrypt_str(&encrypted).unwrap());
}

#[cfg(not(feature = "crypto"))]
fn main() {}
