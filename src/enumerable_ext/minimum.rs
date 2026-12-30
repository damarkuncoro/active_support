/// Return the minimum element in the slice.
pub fn minimum<T: Ord>(slice: &[T]) -> Option<&T> {
    slice.iter().min()
}
