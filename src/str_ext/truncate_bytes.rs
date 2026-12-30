/// Truncate `s` to at most `max_bytes` UTF-8 bytes without splitting characters.
///
/// Mirrors `String#truncate_bytes` from ActiveSupport.
/// Returns `Err` if `omission.len() > max_bytes` and `s.len() > max_bytes`.
///
/// Note: this operates on bytes/chars, not grapheme clusters, and returns an
/// error instead of raising when the omission is too large.
pub fn truncate_bytes(s: &str, max_bytes: usize, omission: &str) -> Result<String, String> {
    if s.len() <= max_bytes {
        return Ok(s.to_string());
    }
    if omission.len() > max_bytes {
        return Err(format!(
            "Omission {:?} is {} bytes, larger than the truncation length of {} bytes",
            omission,
            omission.len(),
            max_bytes
        ));
    }
    if omission.len() == max_bytes {
        return Ok(omission.to_string());
    }
    let cut_at = max_bytes - omission.len();
    let mut end = 0;
    for ch in s.chars() {
        let next = end + ch.len_utf8();
        if next <= cut_at {
            end = next;
        } else {
            break;
        }
    }
    let mut out = String::with_capacity(end + omission.len());
    out.push_str(&s[..end]);
    out.push_str(omission);
    Ok(out)
}
