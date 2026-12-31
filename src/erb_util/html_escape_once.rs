use super::is_html_entity::is_html_entity;

/// Escape HTML special characters without double-escaping existing HTML entities
/// such as `&amp;`, `&lt;`, `&#39;`, or `&#x27;`.
///
/// Mirrors `ERB::Util.html_escape_once`.
pub fn html_escape_once(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = s[i..].chars().next().unwrap();
        match ch {
            '&' if is_html_entity(&s[i..]) => out.push('&'),
            '&' => out.push_str("&amp;"),
            '>' => out.push_str("&gt;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
        i += ch.len_utf8();
    }
    out
}
