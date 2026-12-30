use std::fmt;
use std::ops::Deref;

use crate::blank::Blank;

/// Wrapper around a `String` providing convenient equality checks, mirroring
/// Rails' `ActiveSupport::StringInquirer`.
///
/// In Ruby this uses `method_missing` for `env.production?`. In Rust use
/// `env.is("production")`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StringInquirer(String);

impl StringInquirer {
    /// Wrap a string value into a `StringInquirer`.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Return `true` if the wrapped value equals `expected`.
    pub fn is(&self, expected: &str) -> bool {
        self.0 == expected
    }

    /// Borrow the underlying string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Unwrap into the owned `String`.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl Deref for StringInquirer {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for StringInquirer {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for StringInquirer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<String> for StringInquirer {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for StringInquirer {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl PartialEq<str> for StringInquirer {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for StringInquirer {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for StringInquirer {
    fn eq(&self, other: &String) -> bool {
        self.0 == *other
    }
}

impl Blank for StringInquirer {
    fn is_blank(&self) -> bool {
        self.0.is_blank()
    }
}
