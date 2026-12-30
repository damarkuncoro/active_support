/// Convert the first character of `s` to uppercase, leaving the rest unchanged.
///
/// Mirrors `String#upcase_first` from ActiveSupport.
pub fn upcase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(chars.as_str());
            out
        }
    }
}
