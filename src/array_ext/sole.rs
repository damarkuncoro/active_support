/// Return the sole element if the slice has length 1.
pub fn sole<T>(slice: &[T]) -> Option<&T> {
    if slice.len() == 1 {
        slice.first()
    } else {
        None
    }
}
