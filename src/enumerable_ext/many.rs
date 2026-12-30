/// Return `true` if more than one element satisfies `predicate`.
///
/// Mirrors `Enumerable#many?` with a block from ActiveSupport.
pub fn many_with<T, F>(slice: &[T], predicate: F) -> bool
where
    F: Fn(&T) -> bool,
{
    let mut count = 0usize;
    for item in slice {
        if predicate(item) {
            count += 1;
            if count > 1 {
                return true;
            }
        }
    }
    false
}
