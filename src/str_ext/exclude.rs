/// Inverse of `contains`: return `true` if `s` does not contain `pattern`.
///
/// Mirrors `String#exclude?` from ActiveSupport.
pub fn exclude(s: &str, pattern: &str) -> bool {
    !s.contains(pattern)
}
