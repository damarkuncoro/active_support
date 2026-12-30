/// Convert the first character of `s` to lowercase, leaving the rest unchanged.
///
/// Mirrors `String#downcase_first` from ActiveSupport.
pub fn downcase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out: String = first.to_lowercase().collect();
            out.push_str(chars.as_str());
            out
        }
    }
}
