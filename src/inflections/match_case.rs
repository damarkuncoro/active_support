use crate::internal::capitalize;

/// Preserve the initial capitalization of `original` on `replacement`.
pub(crate) fn match_case(original: &str, replacement: &str) -> String {
    if original.chars().next().is_some_and(|c| c.is_uppercase()) {
        capitalize(replacement)
    } else {
        replacement.to_string()
    }
}
