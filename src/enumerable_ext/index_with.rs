use std::collections::HashMap;
use std::hash::Hash;

/// Convert a slice to a `HashMap` using each element as the key and `f(elem)` as the value.
///
/// Mirrors `Enumerable#index_with` from ActiveSupport.
pub fn index_with<T, V, F>(slice: &[T], f: F) -> HashMap<T, V>
where
    T: Clone + Eq + Hash,
    F: Fn(&T) -> V,
{
    slice.iter().map(|item| (item.clone(), f(item))).collect()
}
