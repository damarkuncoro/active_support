/// Return the English ordinal suffix (`"st"`, `"nd"`, `"rd"`, or `"th"`) for a numeric string.
///
/// Mirrors `ActiveSupport::Inflector.ordinal`.
pub fn ordinal(s: &str) -> &'static str {
    let n: i64 = match s.trim().parse() {
        Ok(v) => v,
        Err(_) => return "",
    };
    let abs = n.unsigned_abs();
    if (11..=13).contains(&(abs % 100)) {
        "th"
    } else {
        match abs % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}
