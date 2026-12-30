use super::number_to_rounded;

/// Format a number as a percentage string.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_percentage`.
pub fn number_to_percentage(number: f64, precision: usize) -> String {
    format!("{}%", number_to_rounded(number, precision))
}
