/// Sum elements in slice.
pub fn sum<T: Clone + std::iter::Sum<T>>(slice: &[T]) -> T {
    slice.iter().cloned().sum()
}
