/// Returns true if slice does not contain item.
pub fn exclude<T: PartialEq>(slice: &[T], item: &T) -> bool {
    !slice.iter().any(|x| x == item)
}
