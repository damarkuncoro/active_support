use crate::object_ext::is_in;

/// ActiveSupport's `presence_in`: returns a clone if `item` is contained in `collection`.
pub fn presence_in<S, T>(item: &S, collection: &[T]) -> Option<S>
where
    S: PartialEq<T> + Clone,
{
    if is_in(item, collection) {
        Some(item.clone())
    } else {
        None
    }
}
