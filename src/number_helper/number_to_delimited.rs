/// Format a number with grouped thousands delimiters.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_delimited`.
pub fn number_to_delimited(number: f64, delimiter: &str, separator: &str) -> String {
    if !number.is_finite() {
        return number.to_string();
    }
    let formatted = format!("{}", number);
    let (negative, rest) = match formatted.strip_prefix('-') {
        Some(s) => (true, s),
        None => (false, formatted.as_str()),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };

    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push_str(&delimiter.chars().rev().collect::<String>());
        }
        grouped.push(ch);
    }
    let int_out: String = grouped.chars().rev().collect();

    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(&int_out);
    if let Some(frac) = frac_part {
        out.push_str(separator);
        out.push_str(frac);
    }
    out
}
