use crate::internal::capitalize;

/// Camelize a string, controlling whether the first character is uppercase.
pub fn camelize(s: &str, first_upper: bool) -> String {
    let mut out = String::new();
    for (i, part) in s.split(|c: char| c == '_' || c == '-' || c == ' ').enumerate() {
        if part.is_empty() {
            continue;
        }
        let lower = part.to_lowercase();
        if i == 0 && !first_upper {
            out.push_str(&lower);
        } else {
            out.push_str(&capitalize(&lower));
        }
    }
    out
}
