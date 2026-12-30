/// Extract `f` from the first element, returning `None` if the slice is empty.
///
/// Mirrors `Enumerable#pick` from ActiveSupport.
pub fn pick<T, U, F>(slice: &[T], f: F) -> Option<U>
where
    F: Fn(&T) -> U,
{
    slice.first().map(f)
}
