use crate::internal::normalize_to_index;

/// Substring up to and including an index (negative counts from the end).
pub fn to(s: &str, index: isize) -> String {
    let chars: Vec<char> = s.chars().collect();
    match normalize_to_index(chars.len(), index) {
        Some(i) => chars[..=i].iter().collect(),
        None => String::new(),
    }
}
