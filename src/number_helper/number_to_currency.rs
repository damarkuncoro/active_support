use super::number_to_delimited;

/// Format a number as currency with unit, precision, delimiter, and separator.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_currency`.
pub fn number_to_currency(
    number: f64,
    unit: &str,
    precision: usize,
    delimiter: &str,
    separator: &str,
) -> String {
    if !number.is_finite() {
        return format!("{}{}", unit, number);
    }
    let negative = number.is_sign_negative() && number != 0.0;
    let abs_str = format!("{:.prec$}", number.abs(), prec = precision);
    let (int_part, frac_part) = match abs_str.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (abs_str.as_str(), None),
    };
    let int_val: f64 = int_part.parse().unwrap_or(0.0);
    let delimited_int = number_to_delimited(int_val, delimiter, separator);
    let mut body = delimited_int;
    if let Some(frac) = frac_part {
        body.push_str(separator);
        body.push_str(frac);
    }
    if negative {
        format!("-{}{}", unit, body)
    } else {
        format!("{}{}", unit, body)
    }
}
