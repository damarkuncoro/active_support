/// Escape HTML-sensitive characters (`>`, `<`, `&`, `\u{2028}`, `\u{2029}`) in JSON
/// strings so they can be safely embedded inside HTML `<script>` tags.
///
/// Mirrors `ERB::Util.json_escape`.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '>' => out.push_str("\\u003e"),
            '<' => out.push_str("\\u003c"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(ch),
        }
    }
    out
}

/// Alias of `json_escape`, mirroring `ERB::Util.j`.
pub fn j(s: &str) -> String {
    json_escape(s)
}
