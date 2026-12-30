/// Normalize a signed start index against `len`, clamping to `0..=len`.
pub(crate) fn normalize_from_index(len: usize, index: isize) -> usize {
    let len = len as isize;
    (if index < 0 {
        (len + index).max(0)
    } else {
        index.min(len)
    }) as usize
}
