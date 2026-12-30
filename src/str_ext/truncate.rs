/// Truncate with a custom omission.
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
