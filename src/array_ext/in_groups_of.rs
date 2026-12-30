/// Split into groups of fixed `size`, padded with `None`.
pub fn in_groups_of<T: Clone>(slice: &[T], size: usize) -> Vec<Vec<Option<T>>> {
    if size == 0 {
        return vec![];
    }
    slice
        .chunks(size)
        .map(|chunk| {
            let mut group: Vec<Option<T>> = chunk.iter().cloned().map(Some).collect();
            group.resize(size, None);
            group
        })
        .collect()
}
