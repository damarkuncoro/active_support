use super::Blank;
use std::collections::HashSet;

impl<T, S> Blank for HashSet<T, S> {
    /// A hash set is blank if it is empty.
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
