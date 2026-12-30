use super::ActiveDuration;

/// Serialize an `ActiveDuration` into an ISO 8601 duration string (e.g. `"P1Y2M3DT4H5M6S"`).
///
/// Mirrors `ActiveSupport::Duration::ISO8601Serializer`.
pub fn to_iso8601(d: &ActiveDuration) -> String {
    let mut days = d.days;
    let mut weeks = d.weeks;

    let has_date_parts = d.years != 0 || d.months != 0 || d.days != 0;
    if weeks != 0 && has_date_parts {
        days += weeks * 7;
        weeks = 0;
    }

    let mut date = String::new();
    if d.years != 0 {
        date.push_str(&format!("{}Y", d.years));
    }
    if d.months != 0 {
        date.push_str(&format!("{}M", d.months));
    }
    if days != 0 {
        date.push_str(&format!("{}D", days));
    }
    if weeks != 0 {
        date.push_str(&format!("{}W", weeks));
    }

    let mut time = String::new();
    if d.hours != 0 {
        time.push_str(&format!("{}H", d.hours));
    }
    if d.minutes != 0 {
        time.push_str(&format!("{}M", d.minutes));
    }
    if d.seconds != 0 {
        time.push_str(&format!("{}S", d.seconds));
    }

    if date.is_empty() && time.is_empty() {
        return "PT0S".to_string();
    }

    let mut out = String::from("P");
    out.push_str(&date);
    if !time.is_empty() {
        out.push('T');
        out.push_str(&time);
    }
    out
}
