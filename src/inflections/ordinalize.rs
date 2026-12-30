
/// Ordinalize a number string.
pub fn ordinalize(s: &str) -> String {
    // expects numeric string
    let n: i64 = match s.trim().parse() {
        Ok(v) => v,
        Err(_) => return s.to_string(),
    };
    let abs = n.abs();
    let suffix = if (11..=13).contains(&(abs % 100)) {
        "th"
    } else {
        match abs % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{}{}", n, suffix)
}

