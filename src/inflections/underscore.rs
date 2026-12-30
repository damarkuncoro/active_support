/// Convert CamelCase or spaced/hyphenated text to snake_case.
pub fn underscore(s: &str) -> String {
    let mut raw = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                let prev = chars[i - 1];
                let next_lower = chars.get(i + 1).is_some_and(|x| x.is_lowercase());
                if prev.is_lowercase() || prev.is_ascii_digit() || next_lower {
                    raw.push('_');
                }
            }
            raw.extend(c.to_lowercase());
        } else if c == ' ' || c == '-' {
            raw.push('_');
        } else {
            raw.push(c);
        }
    }

    // Single-pass collapse of consecutive underscores.
    let mut out = String::with_capacity(raw.len());
    let mut prev_underscore = false;
    for c in raw.chars() {
        if c == '_' {
            if !prev_underscore {
                out.push('_');
                prev_underscore = true;
            }
        } else {
            out.push(c);
            prev_underscore = false;
        }
    }
    out.trim_matches('_').to_string()
}
