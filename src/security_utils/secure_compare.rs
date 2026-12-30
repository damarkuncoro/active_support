use super::fixed_length_secure_compare;

/// Constant-time comparison for variable-length strings.
///
/// Mirrors `ActiveSupport::SecurityUtils.secure_compare`.
/// Note: returns `false` immediately if byte lengths differ.
pub fn secure_compare(a: &str, b: &str) -> bool {
    a.len() == b.len() && fixed_length_secure_compare(a, b).unwrap_or(false)
}
