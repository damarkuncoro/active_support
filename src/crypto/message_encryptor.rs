use super::message_common::MessageError;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use getrandom::fill as getrandom_fill;
use sha2::Sha256;

/// Encrypts and decrypts messages, mirroring `ActiveSupport::MessageEncryptor`.
///
/// ```
/// use active_support_rs::MessageEncryptor;
/// let encryptor = MessageEncryptor::new("secret");
/// let encrypted = encryptor.encrypt_str("hello").unwrap();
/// assert_eq!(encryptor.decrypt_str(&encrypted).unwrap(), "hello");
/// ```
pub struct MessageEncryptor {
    key: [u8; 32],
}

impl MessageEncryptor {
    /// Create an encryptor using PBKDF2-HMAC-SHA256.
    ///
    /// The default salt is `b"active_support"` and the default iteration count is `65536`.
    /// Use [`MessageEncryptor::with_pbkdf2`] to choose them, or [`MessageEncryptor::from_key`]
    /// for an exact key.
    pub fn new(secret: impl AsRef<[u8]>) -> Self {
        Self::with_pbkdf2(secret, b"active_support", 65536)
    }

    /// Create an encryptor using PBKDF2-HMAC-SHA256 with the given salt and iteration count.
    pub fn with_pbkdf2(secret: impl AsRef<[u8]>, salt: &[u8], iterations: u32) -> Self {
        Self {
            key: pbkdf2::pbkdf2_hmac_array::<Sha256, 32>(secret.as_ref(), salt, iterations),
        }
    }

    /// Create an encryptor from an exact 32-byte key.
    pub fn from_key(key: [u8; 32]) -> Self {
        Self { key }
    }

    /// Encrypt raw bytes into a signed-looking three-part message.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<String, MessageError> {
        self.encrypt_with_rng(plaintext, |nonce| {
            getrandom_fill(nonce).map_err(|error| MessageError::Random(error.to_string()))
        })
    }

    fn encrypt_with_rng<F>(&self, plaintext: &[u8], fill_nonce: F) -> Result<String, MessageError>
    where
        F: FnOnce(&mut [u8; 12]) -> Result<(), MessageError>,
    {
        let cipher = Aes256Gcm::new_from_slice(&self.key).expect("valid 32-byte key");
        let mut nonce_bytes = [0u8; 12];
        fill_nonce(&mut nonce_bytes)?;
        #[allow(deprecated)]
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|_| MessageError::DecryptionFailed)?;
        // aes-gcm appends the 16-byte tag to ciphertext.
        let (body, tag) = ciphertext.split_at(ciphertext.len().saturating_sub(16));
        Ok(format!(
            "{}--{}--{}",
            B64.encode(body),
            B64.encode(nonce_bytes),
            B64.encode(tag)
        ))
    }

    /// Encrypt a UTF-8 string.
    pub fn encrypt_str(&self, plaintext: &str) -> Result<String, MessageError> {
        self.encrypt(plaintext.as_bytes())
    }

    /// Encrypt a JSON value.
    pub fn encrypt_json(&self, value: &serde_json::Value) -> Result<String, MessageError> {
        let bytes = serde_json::to_vec(value).map_err(|e| MessageError::Json(e.to_string()))?;
        self.encrypt(&bytes)
    }

    /// Decrypt a three-part message into raw bytes.
    pub fn decrypt(&self, encrypted: &str) -> Result<Vec<u8>, MessageError> {
        let parts: Vec<&str> = encrypted.split("--").collect();
        if parts.len() != 3 {
            return Err(MessageError::InvalidFormat);
        }
        let body = B64
            .decode(parts[0])
            .map_err(|e| MessageError::Base64(e.to_string()))?;
        let nonce_bytes = B64
            .decode(parts[1])
            .map_err(|e| MessageError::Base64(e.to_string()))?;
        let tag = B64
            .decode(parts[2])
            .map_err(|e| MessageError::Base64(e.to_string()))?;
        if nonce_bytes.len() != 12 || tag.len() != 16 {
            return Err(MessageError::InvalidFormat);
        }
        let mut ciphertext = body;
        ciphertext.extend_from_slice(&tag);

        let cipher = Aes256Gcm::new_from_slice(&self.key).expect("valid 32-byte key");
        #[allow(deprecated)]
        let nonce = Nonce::from_slice(&nonce_bytes);
        cipher
            .decrypt(nonce, ciphertext.as_ref())
            .map_err(|_| MessageError::DecryptionFailed)
    }

    /// Decrypt a message into UTF-8.
    pub fn decrypt_str(&self, encrypted: &str) -> Result<String, MessageError> {
        let bytes = self.decrypt(encrypted)?;
        String::from_utf8(bytes).map_err(|e| MessageError::Utf8(e.to_string()))
    }

    /// Decrypt a message and parse it as JSON.
    pub fn decrypt_json(&self, encrypted: &str) -> Result<serde_json::Value, MessageError> {
        let bytes = self.decrypt(encrypted)?;
        serde_json::from_slice(&bytes).map_err(|e| MessageError::Json(e.to_string()))
    }
}

#[cfg(test)]
#[path = "message_encryptor_tests.rs"]
mod tests;
