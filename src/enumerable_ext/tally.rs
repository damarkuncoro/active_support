use std::collections::HashMap;

/// Count occurrences of each element in slice.
pub fn tally<T: Eq + std::hash::Hash + Clone>(slice: &[T]) -> HashMap<T, usize> {
    let mut out = HashMap::new();
    for x in slice {
        *out.entry(x.clone()).or_insert(0) += 1;
    }
    out
}
