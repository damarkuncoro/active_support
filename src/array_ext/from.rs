use crate::internal::normalize_from_index;

/// Return a subslice starting from `index` (negative counts from the end).
pub fn from<T>(slice: &[T], index: isize) -> &[T] {
    let i = normalize_from_index(slice.len(), index);
    if i >= slice.len() {
        &[]
    } else {
        &slice[i..]
    }
}
