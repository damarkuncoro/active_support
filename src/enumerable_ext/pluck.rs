/// Extract a field value from each element.
pub fn pluck<T, U, F: Fn(&T) -> U>(slice: &[T], f: F) -> Vec<U> {
    slice.iter().map(f).collect()
}
