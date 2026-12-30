//! String core extensions from ActiveSupport.

use crate::blank::Blank;
use crate::inflections::Inflector;

mod squish;
mod truncate;
mod truncate_words;
mod remove;
mod indent;
mod at;
mod from;
mod to;
mod first;
mod last;
mod strip_heredoc;

pub use squish::squish;
pub use truncate::truncate_with_omission;
pub use truncate_words::truncate_words_with_omission;
pub use remove::remove;
pub use indent::indent_with;
pub use at::at;
pub use from::from;
pub use to::to;
pub use first::first;
pub use last::last;
pub use strip_heredoc::strip_heredoc;

/// String core extensions from ActiveSupport.
pub trait StrExt: Inflector + Blank {
    /// Collapse whitespace to a single space and trim.
    fn squish(&self) -> String;
    /// Truncate to max length with `...`.
    fn truncate(&self, max_length: usize) -> String {
        self.truncate_with_omission(max_length, "...")
    }
    /// Truncate with a custom omission.
    fn truncate_with_omission(&self, max_length: usize, omission: &str) -> String;
    /// Truncate to max words with `...`.
    fn truncate_words(&self, max_words: usize) -> String {
        self.truncate_words_with_omission(max_words, "...")
    }
    /// Truncate words with a custom omission.
    fn truncate_words_with_omission(&self, max_words: usize, omission: &str) -> String;
    /// Remove all occurrences of a pattern.
    fn remove(&self, pattern: &str) -> String;
    /// Indent each line by 2 spaces.
    fn indent(&self, amount: usize) -> String {
        self.indent_with(amount, "  ")
    }
    /// Indent each line with a custom pad.
    fn indent_with(&self, amount: usize, pad: &str) -> String;
    /// Character at an index.
    fn at(&self, index: isize) -> Option<String>;
    /// Substring from an index.
    fn from(&self, index: isize) -> String;
    /// Substring up to an index.
    fn to(&self, index: isize) -> String;
    /// First n characters.
    fn first(&self, n: usize) -> String;
    /// Last n characters.
    fn last(&self, n: usize) -> String;
    /// Remove common leading indentation.
    fn strip_heredoc(&self) -> String;
}

impl StrExt for str {
    fn squish(&self) -> String {
        squish(self)
    }
    fn truncate_with_omission(&self, max_length: usize, omission: &str) -> String {
        truncate_with_omission(self, max_length, omission)
    }
    fn truncate_words_with_omission(&self, max_words: usize, omission: &str) -> String {
        truncate_words_with_omission(self, max_words, omission)
    }
    fn remove(&self, pattern: &str) -> String {
        remove(self, pattern)
    }
    fn indent_with(&self, amount: usize, pad: &str) -> String {
        indent_with(self, amount, pad)
    }
    fn at(&self, index: isize) -> Option<String> {
        at(self, index)
    }
    fn from(&self, index: isize) -> String {
        from(self, index)
    }
    fn to(&self, index: isize) -> String {
        to(self, index)
    }
    fn first(&self, n: usize) -> String {
        first(self, n)
    }
    fn last(&self, n: usize) -> String {
        last(self, n)
    }
    fn strip_heredoc(&self) -> String {
        strip_heredoc(self)
    }
}
