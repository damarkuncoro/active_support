/// Escape HTML special characters (`&`, `>`, `<`, `"`, `'`).
///
/// Mirrors `ERB::Util.html_escape`.
pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '>' => out.push_str("&gt;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Alias of `html_escape`, mirroring `ERB::Util.h`.
pub fn h(s: &str) -> String {
    html_escape(s)
}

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
            '&' => {
                if is_html_entity(&s[i..]) {
                    out.push('&');
                } else {
                    out.push_str("&amp;");
                }
            }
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

fn is_html_entity(rest: &str) -> bool {
    let Some(after_amp) = rest.strip_prefix('&') else {
        return false;
    };
    let Some(semi_idx) = after_amp.find(';') else {
        return false;
    };
    let body = &after_amp[..semi_idx];
    if body.is_empty() {
        return false;
    }
    if let Some(hex) = body
        .strip_prefix("#x")
        .or_else(|| body.strip_prefix("#X"))
    {
        !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())
    } else if let Some(dec) = body.strip_prefix('#') {
        !dec.is_empty() && dec.bytes().all(|b| b.is_ascii_digit())
    } else {
        body.bytes().all(|b| b.is_ascii_alphabetic())
    }
}
