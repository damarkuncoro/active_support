use super::Blank;
use std::collections::HashMap;

impl<K, V, S> Blank for HashMap<K, V, S> {
    /// A hash map is blank if it is empty.
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
