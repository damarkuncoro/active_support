/// Trait providing `blank?`, `present?` and `presence`.
pub trait Blank {
    /// Returns true if the value is blank.
    fn is_blank(&self) -> bool;

    /// Returns true if the value is present (not blank).
    fn is_present(&self) -> bool {
        !self.is_blank()
    }

    /// Returns `Some(self)` if present, otherwise `None`.
    fn presence(&self) -> Option<&Self> {
        if self.is_present() {
            Some(self)
        } else {
            None
        }
    }
}

/// Trait alias for ergonomics (ActiveSupport uses `present?`).
pub trait Present: Blank {
    /// Returns true if present.
    fn present(&self) -> bool {
        self.is_present()
    }
}

impl<T: Blank> Present for T {}
