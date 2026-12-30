/// Cardinality checks.
pub fn many<T>(slice: &[T]) -> bool {
    slice.len() > 1
}

pub fn sole<T>(slice: &[T]) -> Option<&T> {
    if slice.len() == 1 {
        slice.first()
    } else {
        None
    }
}
