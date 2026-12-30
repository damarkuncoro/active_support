/// ActiveSupport's `in?`: returns true if item is contained in `collection`.
pub fn is_in<S, T>(item: &S, collection: &[T]) -> bool
where
    S: PartialEq<T>,
{
    collection.iter().any(|x| item == x)
}
