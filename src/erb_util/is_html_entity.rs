pub(super) fn is_html_entity(rest: &str) -> bool {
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
    if let Some(hex) = body.strip_prefix("#x").or_else(|| body.strip_prefix("#X")) {
        !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())
    } else if let Some(dec) = body.strip_prefix('#') {
        !dec.is_empty() && dec.bytes().all(|b| b.is_ascii_digit())
    } else {
        body.bytes().all(|b| b.is_ascii_alphabetic())
    }
}
