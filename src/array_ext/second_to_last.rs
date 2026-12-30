/// Second-to-last element (`self[-2]`).
pub fn second_to_last<T>(slice: &[T]) -> Option<&T> {
    slice.len().checked_sub(2).and_then(|i| slice.get(i))
}
