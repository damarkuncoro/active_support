use std::collections::HashMap;
use super::Blank;

impl<K, V, S> Blank for HashMap<K, V, S> {
    /// A hash map is blank if it is empty.
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
