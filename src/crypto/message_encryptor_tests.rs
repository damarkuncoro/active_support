use super::{MessageEncryptor, MessageError};

#[test]
fn encryption_returns_rng_errors_instead_of_panicking() {
    let encryptor = MessageEncryptor::from_key([7; 32]);
    let result = encryptor.encrypt_with_rng(b"payload", |_| {
        Err(MessageError::Random("forced failure".to_string()))
    });
    assert_eq!(
        result,
        Err(MessageError::Random("forced failure".to_string()))
    );
}
