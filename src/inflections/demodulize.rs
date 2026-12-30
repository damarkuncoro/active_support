
/// Demodulize a string.
pub fn demodulize(s: &str) -> String {
    s.rsplit("::").next().unwrap_or(s).to_string()
}

