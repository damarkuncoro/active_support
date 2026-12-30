/// Return the maximum element in the slice.
pub fn maximum<T: Ord>(slice: &[T]) -> Option<&T> {
    slice.iter().max()
}
