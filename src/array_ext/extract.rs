/// Remove and return all elements matching `predicate`, preserving order.
///
/// Mirrors `Array#extract!` from ActiveSupport.
pub fn extract<T, F>(vec: &mut Vec<T>, mut predicate: F) -> Vec<T>
where
    F: FnMut(&T) -> bool,
{
    let mut extracted = Vec::new();
    let mut i = 0;
    while i < vec.len() {
        if predicate(&vec[i]) {
            extracted.push(vec.remove(i));
        } else {
            i += 1;
        }
    }
    extracted
}
