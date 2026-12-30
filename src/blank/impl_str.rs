use super::Blank;

impl Blank for str {
    /// A string slice is blank if it contains only whitespace.
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }
}
