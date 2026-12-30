/// Split into `number` groups of nearly equal size.
pub fn in_groups<T: Clone>(slice: &[T], number: usize) -> Vec<Vec<T>> {
    if number == 0 {
        return vec![];
    }
    let size = slice.len().div_ceil(number);
    (0..number)
        .map(|i| {
            let start = i * size;
            let end = (start + size).min(slice.len());
            slice[start..end].to_vec()
        })
        .collect()
}
