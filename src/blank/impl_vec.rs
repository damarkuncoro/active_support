use super::Blank;

impl<T> Blank for Vec<T> {
    /// A vector is blank if it is empty.
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
