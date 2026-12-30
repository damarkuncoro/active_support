
/// Underscore a string.
pub fn underscore(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                let prev = chars[i - 1];
                let next_lower = chars.get(i + 1).map(|x| x.is_lowercase()).unwrap_or(false);
                if prev.is_lowercase() || prev.is_digit(10) || next_lower {
                    out.push('_');
                }
            }
            out.push(c.to_lowercase().next().unwrap_or(c));
        } else {
            out.push(c);
        }
    }
    // replace spaces/hyphens with underscores
    out = out.replace(' ', "_").replace('-', "_");
    // collapse multiple underscores
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    out.trim_matches('_').to_string()
}

