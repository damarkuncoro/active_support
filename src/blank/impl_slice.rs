use super::Blank;

impl<T> Blank for [T] {
    /// A slice is blank if it is empty.
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
