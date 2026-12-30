/// Split slice into groups by a separator value.
pub fn split<T: PartialEq + Clone>(slice: &[T], value: &T) -> Vec<Vec<T>> {
    let mut groups = Vec::new();
    let mut current = Vec::new();
    for x in slice {
        if x == value {
            groups.push(std::mem::take(&mut current));
        } else {
            current.push(x.clone());
        }
    }
    groups.push(current);
    groups
}
