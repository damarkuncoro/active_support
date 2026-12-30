/// Truncate with a custom omission.
///
/// Note: this counts Unicode scalar values (chars), not grapheme clusters, and
/// does not support a `separator` option. When `max_length` is smaller than the
/// omission length, the omission is truncated to `max_length` (Rails returns the
/// full omission instead).
pub fn truncate_with_omission(s: &str, max_length: usize, omission: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_length {
        return s.to_string();
    }
    let om = omission.chars().count();
    if max_length <= om {
        return omission.chars().take(max_length).collect();
    }
    let keep = max_length - om;
    let mut out: String = chars[..keep].iter().collect();
    out.push_str(omission);
    out
}
