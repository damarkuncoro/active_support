
/// Parameterize a string.
pub fn parameterize(s: &str, separator: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = true;
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.push(c.to_lowercase().next().unwrap_or(c));
            prev_sep = false;
        } else if !prev_sep {
            out.push_str(separator);
            prev_sep = true;
        }
    }
    out.trim_matches(|c: char| !c.is_alphanumeric()).to_string()
    // trim trailing separator
}

