use std::collections::HashMap;

/// Index slice elements by a key generator function.
pub fn index_by<T: Clone, K: Eq + std::hash::Hash, F: Fn(&T) -> K>(
    slice: &[T],
    f: F,
) -> HashMap<K, T> {
    let mut out = HashMap::new();
    for x in slice {
        out.insert(f(x), x.clone());
    }
    out
}
