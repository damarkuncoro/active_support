/// Normalize a signed inclusive end index against `len`.
/// Returns `None` if the resolved index falls before `0`.
pub(crate) fn normalize_to_index(len: usize, index: isize) -> Option<usize> {
    let len = len as isize;
    let i = if index < 0 {
        (len + index).max(-1)
    } else {
        index.min(len - 1)
    };
    if i < 0 {
        None
    } else {
        Some(i as usize)
    }
}
