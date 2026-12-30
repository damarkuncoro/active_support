use super::Blank;

impl Blank for bool {
    /// A bool is blank if it is false.
    fn is_blank(&self) -> bool {
        !*self
    }
}
