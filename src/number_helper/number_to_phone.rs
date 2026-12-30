/// Format a numeric string as a phone number.
///
/// Mirrors `ActiveSupport::NumberHelper#number_to_phone`.
pub fn number_to_phone(
    number: &str,
    area_code: bool,
    delimiter: &str,
    extension: Option<&str>,
    country_code: Option<&str>,
) -> String {
    let digits = number.trim();
    let mut out = String::new();

    if let Some(cc) = country_code {
        let cc = cc.trim();
        if !cc.is_empty() {
            out.push('+');
            out.push_str(cc);
            out.push_str(delimiter);
        }
    }

    let len = digits.len();
    if len >= 7 && digits.bytes().all(|b| b.is_ascii_digit()) {
        let last4 = &digits[len - 4..];
        let mid3 = &digits[len - 7..len - 4];
        let area = &digits[..len - 7];
        if area_code && !area.is_empty() {
            out.push_str(&format!("({}) {}{}{}", area, mid3, delimiter, last4));
        } else if !area.is_empty() {
            out.push_str(&format!(
                "{}{}{}{}{}",
                area, delimiter, mid3, delimiter, last4
            ));
        } else {
            out.push_str(&format!("{}{}{}", mid3, delimiter, last4));
        }
    } else {
        out.push_str(digits);
    }

    if let Some(ext) = extension {
        let ext = ext.trim();
        if !ext.is_empty() {
            out.push_str(" x ");
            out.push_str(ext);
        }
    }

    out
}
