/// Slice helpers.
pub fn from<T>(slice: &[T], index: isize) -> &[T] {
    let len = slice.len() as isize;
    let i = if index < 0 {
        (len + index).max(0)
    } else {
        index.min(len)
    } as usize;
    if i >= slice.len() {
        &[]
    } else {
        &slice[i..]
    }
}

pub fn to<T>(slice: &[T], index: isize) -> &[T] {
    let len = slice.len() as isize;
    let i = if index < 0 {
        (len + index).max(-1)
    } else {
        index.min(len - 1)
    };
    if i < 0 {
        &[]
    } else {
        &slice[..=i as usize]
    }
}
