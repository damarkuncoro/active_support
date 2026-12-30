
/// Humanize a string.
pub fn humanize(s: &str) -> String {
    let mut t = s.replace('_', " ");
    // strip trailing _id
    if t.ends_with(" id") {
        t = t[..t.len() - 3].to_string();
    }
    // capitalize first
    let mut chars: Vec<char> = t.chars().collect();
    if let Some(first) = chars.first_mut() {
        *first = first.to_uppercase().next().unwrap_or(*first);
    }
    chars.into_iter().collect()
}

