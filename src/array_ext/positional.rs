/// Positional element accessors.
pub fn second<T>(slice: &[T]) -> Option<&T> {
    slice.get(1)
}
pub fn third<T>(slice: &[T]) -> Option<&T> {
    slice.get(2)
}
pub fn fourth<T>(slice: &[T]) -> Option<&T> {
    slice.get(3)
}
pub fn fifth<T>(slice: &[T]) -> Option<&T> {
    slice.get(4)
}
pub fn forty_two<T>(slice: &[T]) -> Option<&T> {
    slice.get(41)
}
