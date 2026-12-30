use std::fmt;

/// Error returned by `sole` when a range or collection does not contain exactly one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoleItemExpectedError(pub String);

impl fmt::Display for SoleItemExpectedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for SoleItemExpectedError {}
