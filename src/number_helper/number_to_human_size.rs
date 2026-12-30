/// Format a byte count into a human-readable storage size using 1024-based units.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_human_size`.
pub fn number_to_human_size(bytes: f64, precision: usize) -> String {
    if !bytes.is_finite() {
        return bytes.to_string();
    }
    const UNITS: [&str; 8] = ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB"];
    const BASE: f64 = 1024.0;

    let abs = bytes.abs();
    if abs < BASE {
        let int_bytes = bytes as i64;
        let unit = if int_bytes.abs() == 1 {
            "Byte"
        } else {
            "Bytes"
        };
        return format!("{} {}", int_bytes, unit);
    }

    let max_exp = UNITS.len() - 1;
    let exp = (abs.log(BASE).floor() as usize).min(max_exp);
    let value = bytes / BASE.powi(exp as i32);

    let abs_value = value.abs();
    let digits_before_decimal = if abs_value >= 1.0 {
        abs_value.log10().floor() as usize + 1
    } else {
        1
    };
    let decimal_places = precision.saturating_sub(digits_before_decimal);

    let formatted = format!("{:.prec$}", value, prec = decimal_places);
    let trimmed = strip_insignificant_zeros(&formatted);
    format!("{} {}", trimmed, UNITS[exp])
}

fn strip_insignificant_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    trimmed.to_string()
}
