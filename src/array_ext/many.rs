/// Return true if the slice contains more than one element.
pub fn many<T>(slice: &[T]) -> bool {
    slice.len() > 1
}
