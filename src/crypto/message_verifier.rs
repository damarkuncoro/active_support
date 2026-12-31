use super::message_common::MessageError;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use hex;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Signs and verifies messages, mirroring `ActiveSupport::MessageVerifier`.
///
/// ```
/// use active_support_rs::MessageVerifier;
/// let verifier = MessageVerifier::new("secret");
/// let signed = verifier.generate_str("hello");
/// assert_eq!(verifier.verify_str(&signed).unwrap(), "hello");
/// ```
pub struct MessageVerifier {
    secret: Vec<u8>,
}

impl MessageVerifier {
    /// Create a verifier from a secret key.
    pub fn new(secret: impl AsRef<[u8]>) -> Self {
        Self {
            secret: secret.as_ref().to_vec(),
        }
    }

    fn sign(&self, data: &str) -> Vec<u8> {
        #[allow(deprecated)]
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("hmac accepts any key");
        mac.update(data.as_bytes());
        mac.finalize().into_bytes().to_vec()
    }

    /// Sign raw bytes and return a signed string.
    pub fn generate(&self, message: &[u8]) -> String {
        let data = B64.encode(message);
        let signature = hex::encode(self.sign(&data));
        format!("{data}--{signature}")
    }

    /// Sign a UTF-8 string and return a signed string.
    pub fn generate_str(&self, message: &str) -> String {
        self.generate(message.as_bytes())
    }

    /// Sign a JSON value and return a signed string.
    pub fn generate_json(&self, value: &serde_json::Value) -> Result<String, MessageError> {
        let bytes = serde_json::to_vec(value).map_err(|e| MessageError::Json(e.to_string()))?;
        Ok(self.generate(&bytes))
    }

    /// Verify a signed string and return the original bytes.
    pub fn verify(&self, signed: &str) -> Result<Vec<u8>, MessageError> {
        let (data, signature) = signed
            .rsplit_once("--")
            .ok_or(MessageError::InvalidFormat)?;
        let actual = hex::decode(signature).map_err(|e| MessageError::Base64(e.to_string()))?;
        #[allow(deprecated)]
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("hmac accepts any key");
        mac.update(data.as_bytes());
        mac.verify_slice(&actual)
            .map_err(|_| MessageError::InvalidSignature)?;
        B64.decode(data)
            .map_err(|e| MessageError::Base64(e.to_string()))
    }

    /// Verify a signed string and return it as UTF-8.
    pub fn verify_str(&self, signed: &str) -> Result<String, MessageError> {
        let bytes = self.verify(signed)?;
        String::from_utf8(bytes).map_err(|e| MessageError::Utf8(e.to_string()))
    }

    /// Verify a signed string and parse it as JSON.
    pub fn verify_json(&self, signed: &str) -> Result<serde_json::Value, MessageError> {
        let bytes = self.verify(signed)?;
        serde_json::from_slice(&bytes).map_err(|e| MessageError::Json(e.to_string()))
    }
}
