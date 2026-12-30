/// Third-to-last element (`self[-3]`).
pub fn third_to_last<T>(slice: &[T]) -> Option<&T> {
    slice.len().checked_sub(3).and_then(|i| slice.get(i))
}
