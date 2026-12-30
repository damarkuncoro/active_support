
/// Camelize a string (first upper).
pub fn camelize(s: &str, first_upper: bool) -> String {
    let mut out = String::new();
    for (i, part) in s.split(|c: char| c == '_' || c == '-' || c == ' ').enumerate() {
        if part.is_empty() {
            continue;
        }
        let mut chars: Vec<char> = part.chars().collect();
        if i == 0 && !first_upper {
            // lowercase first
            if let Some(first) = chars.first_mut() {
                *first = first.to_lowercase().next().unwrap_or(*first);
            }
        } else {
            if let Some(first) = chars.first_mut() {
                *first = first.to_uppercase().next().unwrap_or(*first);
            }
        }
        // lowercase rest? keep as-is but lowercase? ActiveSupport lowercases rest. Do lowercase rest.
        for c in chars.iter_mut().skip(1) {
            *c = c.to_lowercase().next().unwrap_or(*c);
        }
        out.extend(chars);
    }
    out
}

