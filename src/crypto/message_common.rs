/// Errors returned by message signing and encryption helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageError {
    InvalidFormat,
    InvalidSignature,
    DecryptionFailed,
    Base64(String),
    Random(String),
    Utf8(String),
    Json(String),
}

impl std::fmt::Display for MessageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageError::InvalidFormat => write!(f, "invalid message format"),
            MessageError::InvalidSignature => write!(f, "invalid signature"),
            MessageError::DecryptionFailed => write!(f, "decryption failed"),
            MessageError::Base64(e) => write!(f, "base64 error: {e}"),
            MessageError::Random(e) => write!(f, "random number generator error: {e}"),
            MessageError::Utf8(e) => write!(f, "utf8 error: {e}"),
            MessageError::Json(e) => write!(f, "json error: {e}"),
        }
    }
}

impl std::error::Error for MessageError {}
