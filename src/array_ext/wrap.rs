/// Wrap an `Option<T>` into a `Vec<T>` (`None` -> empty vec, `Some(x)` -> `vec![x]`).
///
/// Mirrors `Array.wrap` from ActiveSupport.
pub fn wrap<T>(value: Option<T>) -> Vec<T> {
    match value {
        Some(v) => vec![v],
        None => Vec::new(),
    }
}
