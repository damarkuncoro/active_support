use crate::internal::normalize_from_index;

/// Substring from an index (negative counts from the end).
pub fn from(s: &str, index: isize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let i = normalize_from_index(chars.len(), index);
    if i >= chars.len() {
        return String::new();
    }
    chars[i..].iter().collect()
}
