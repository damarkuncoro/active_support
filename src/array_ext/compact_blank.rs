use crate::blank::Blank;

/// Remove blank elements from slice.
pub fn compact_blank<T: Blank + Clone>(slice: &[T]) -> Vec<T> {
    slice.iter().filter(|x| x.is_present()).cloned().collect()
}
