use super::Blank;

impl Blank for () {
    /// The unit type is always blank.
    fn is_blank(&self) -> bool {
        true
    }
}
