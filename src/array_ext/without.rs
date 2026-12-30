/// Exclude elements matching given values.
pub fn without<T: PartialEq + Clone>(slice: &[T], values: &[T]) -> Vec<T> {
    slice
        .iter()
        .filter(|x| !values.iter().any(|v| v == *x))
        .cloned()
        .collect()
}
