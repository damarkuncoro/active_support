/// Return the third element of the slice.
pub fn third<T>(slice: &[T]) -> Option<&T> {
    slice.get(2)
}
