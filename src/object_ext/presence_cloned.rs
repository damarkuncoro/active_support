use crate::blank::Blank;

/// ActiveSupport's `presence`: returns a clone if present.
pub fn presence_cloned<T: Blank + Clone>(item: &T) -> Option<T> {
    if item.is_present() {
        Some(item.clone())
    } else {
        None
    }
}
