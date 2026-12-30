
/// Deconstantize a string.
pub fn deconstantize(s: &str) -> String {
    match s.rfind("::") {
        Some(i) => s[..i].to_string(),
        None => String::new(),
    }
}

