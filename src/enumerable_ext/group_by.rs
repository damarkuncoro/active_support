use std::collections::HashMap;

/// Group slice elements by a key generator function.
pub fn group_by<T: Clone, K: Eq + std::hash::Hash, F: Fn(&T) -> K>(
    slice: &[T],
    f: F,
) -> HashMap<K, Vec<T>> {
    let mut out: HashMap<K, Vec<T>> = HashMap::new();
    for x in slice {
        out.entry(f(x)).or_default().push(x.clone());
    }
    out
}
