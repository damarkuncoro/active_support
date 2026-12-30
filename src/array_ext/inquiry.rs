use crate::array_inquirer::ArrayInquirer;

/// Wrap a slice into an `ArrayInquirer` by cloning its elements.
///
/// Mirrors `Array#inquiry` from ActiveSupport.
pub fn inquiry<T: Clone>(slice: &[T]) -> ArrayInquirer<T> {
    ArrayInquirer::new(slice.to_vec())
}
