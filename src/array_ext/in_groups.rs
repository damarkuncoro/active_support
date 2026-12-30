/// Split into n groups.
pub fn in_groups<T: Clone>(slice: &[T], number: usize) -> Vec<Vec<T>> {
    if number == 0 {
        return vec![];
    }
    let size = (slice.len() + number - 1) / number;
    let mut groups = Vec::new();
    for i in 0..number {
        let start = i * size;
        let end = (start + size).min(slice.len());
        groups.push(slice[start..end].to_vec());
    }
    groups
}

/// Split into groups of fixed size padded with None.
pub fn in_groups_of<T: Clone>(slice: &[T], size: usize) -> Vec<Vec<Option<T>>> {
    if size == 0 {
        return vec![];
    }
    let mut groups = Vec::new();
    let mut i = 0;
    while i < slice.len() {
        let mut g = Vec::with_capacity(size);
        for j in 0..size {
            if i + j < slice.len() {
                g.push(Some(slice[i + j].clone()));
            } else {
                g.push(None);
            }
        }
        groups.push(g);
        i += size;
    }
    groups
}
