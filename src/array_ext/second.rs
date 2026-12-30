/// Return the second element of the slice.
pub fn second<T>(slice: &[T]) -> Option<&T> {
    slice.get(1)
}
