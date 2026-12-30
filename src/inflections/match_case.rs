pub(crate) fn match_case(original: &str, replacement: &str) -> String {
    if original.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
        let mut chars: Vec<char> = replacement.chars().collect();
        if let Some(first) = chars.first_mut() {
            *first = first.to_uppercase().next().unwrap_or(*first);
        }
        chars.into_iter().collect()
    } else {
        replacement.to_string()
    }
}
