use crate::internal::normalize_to_index;

/// Return a subslice up to and including `index` (negative counts from the end).
pub fn to<T>(slice: &[T], index: isize) -> &[T] {
    match normalize_to_index(slice.len(), index) {
        Some(i) => &slice[..=i],
        None => &[],
    }
}
