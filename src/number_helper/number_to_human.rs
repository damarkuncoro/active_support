/// Format a number into a human-readable label (Thousand, Million, Billion, ...).
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_human`.
pub fn number_to_human(number: f64, precision: usize) -> String {
    if !number.is_finite() {
        return number.to_string();
    }
    const UNITS: [(f64, &str); 5] = [
        (1e15, "Quadrillion"),
        (1e12, "Trillion"),
        (1e9, "Billion"),
        (1e6, "Million"),
        (1e3, "Thousand"),
    ];

    let abs = number.abs();
    for (threshold, unit) in UNITS {
        if abs >= threshold {
            let formatted = format!("{:.prec$}", number / threshold, prec = precision);
            let trimmed = if formatted.contains('.') {
                formatted
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            } else {
                formatted
            };
            return format!("{} {}", trimmed, unit);
        }
    }

    let formatted = format!("{:.prec$}", number, prec = precision);
    if formatted.contains('.') {
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        formatted
    }
}
