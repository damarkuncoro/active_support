/// Format a number rounded to the specified decimal precision.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_rounded`.
pub fn number_to_rounded(number: f64, precision: usize) -> String {
    format!("{:.prec$}", number, prec = precision)
}
