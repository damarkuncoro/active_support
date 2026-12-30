/// Minimum element.
pub fn minimum<T: Ord>(slice: &[T]) -> Option<&T> {
    slice.iter().min()
}

/// Maximum element.
pub fn maximum<T: Ord>(slice: &[T]) -> Option<&T> {
    slice.iter().max()
}
