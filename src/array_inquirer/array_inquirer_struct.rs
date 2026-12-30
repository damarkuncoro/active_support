use std::ops::Deref;

use crate::blank::Blank;

/// Wrapper around a `Vec<T>` providing convenient membership queries,
/// mirroring Rails' `ActiveSupport::ArrayInquirer`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayInquirer<T>(Vec<T>);

impl<T> ArrayInquirer<T> {
    /// Wrap a `Vec<T>` into an `ArrayInquirer`.
    pub fn new(values: Vec<T>) -> Self {
        Self(values)
    }

    /// Return `true` if the collection is non-empty (matching `any?` with no args).
    pub fn any(&self) -> bool {
        !self.0.is_empty()
    }

    /// Return `true` if any element matches any of the candidate strings.
    pub fn any_of(&self, candidates: &[&str]) -> bool
    where
        T: AsRef<str>,
    {
        candidates
            .iter()
            .any(|candidate| self.0.iter().any(|item| item.as_ref() == *candidate))
    }

    /// Return `true` if the collection contains `candidate`.
    pub fn is(&self, candidate: &str) -> bool
    where
        T: AsRef<str>,
    {
        self.0.iter().any(|item| item.as_ref() == candidate)
    }

    /// Unwrap into the owned `Vec<T>`.
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
}

impl<T> Deref for ArrayInquirer<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<Vec<T>> for ArrayInquirer<T> {
    fn from(values: Vec<T>) -> Self {
        Self(values)
    }
}

impl<T: Blank> Blank for ArrayInquirer<T> {
    fn is_blank(&self) -> bool {
        self.0.is_empty()
    }
}
