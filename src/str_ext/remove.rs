/// Remove all occurrences of a pattern.
pub fn remove(s: &str, pattern: &str) -> String {
    s.replace(pattern, "")
}
