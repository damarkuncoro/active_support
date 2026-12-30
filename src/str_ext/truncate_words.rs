/// Truncate words with a custom omission.
///
/// Note: splits on Unicode whitespace and does not support a `separator` option.
pub fn truncate_words_with_omission(s: &str, max_words: usize, omission: &str) -> String {
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.len() <= max_words {
        return s.to_string();
    }
    let mut out = words[..max_words].join(" ");
    out.push_str(omission);
    out
}
