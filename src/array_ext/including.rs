/// Return a new `Vec` containing all elements of `slice` followed by `values`.
///
/// Mirrors `Array#including` from ActiveSupport.
pub fn including<T: Clone>(slice: &[T], values: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(slice.len() + values.len());
    out.extend_from_slice(slice);
    out.extend_from_slice(values);
    out
}
