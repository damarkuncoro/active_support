use crate::internal::capitalize;

/// Humanize a string by replacing underscores with spaces, stripping trailing `_id`, and capitalizing.
pub fn humanize(s: &str) -> String {
    let mut t = s.replace('_', " ");
    if let Some(stripped) = t.strip_suffix(" id") {
        t = stripped.to_string();
    }
    capitalize(&t)
}
