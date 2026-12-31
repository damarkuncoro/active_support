use super::ActiveDuration;

/// Serialize an `ActiveDuration` into an ISO 8601 duration string (e.g. `"P1Y2M3DT4H5M6S"`).
///
/// Mirrors `ActiveSupport::Duration::ISO8601Serializer`.
pub fn to_iso8601(d: &ActiveDuration) -> String {
    let components = [
        d.years, d.months, d.weeks, d.days, d.hours, d.minutes, d.seconds,
    ];
    let has_positive = components.iter().any(|value| *value > 0);
    let has_negative = components.iter().any(|value| *value < 0);
    if has_positive && has_negative {
        let total_seconds = d.in_seconds();
        let sign = if total_seconds < 0 { "-" } else { "" };
        return format!("{sign}PT{}S", total_seconds.unsigned_abs());
    }

    let mut days = d.days;
    let mut weeks = d.weeks;
    let negative = has_negative;
    let format_component = |value: i64| {
        if negative {
            value.unsigned_abs().to_string()
        } else {
            value.to_string()
        }
    };

    let has_date_parts = d.years != 0 || d.months != 0 || d.days != 0;
    if weeks != 0 && has_date_parts {
        days = days.saturating_add(weeks.saturating_mul(7));
        weeks = 0;
    }

    let mut date = String::new();
    if d.years != 0 {
        date.push_str(&format!("{}Y", format_component(d.years)));
    }
    if d.months != 0 {
        date.push_str(&format!("{}M", format_component(d.months)));
    }
    if days != 0 {
        date.push_str(&format!("{}D", format_component(days)));
    }
    if weeks != 0 {
        date.push_str(&format!("{}W", format_component(weeks)));
    }

    let mut time = String::new();
    if d.hours != 0 {
        time.push_str(&format!("{}H", format_component(d.hours)));
    }
    if d.minutes != 0 {
        time.push_str(&format!("{}M", format_component(d.minutes)));
    }
    if d.seconds != 0 {
        time.push_str(&format!("{}S", format_component(d.seconds)));
    }

    if date.is_empty() && time.is_empty() {
        return "PT0S".to_string();
    }

    let mut out = if negative {
        String::from("-P")
    } else {
        String::from("P")
    };
    out.push_str(&date);
    if !time.is_empty() {
        out.push('T');
        out.push_str(&time);
    }
    out
}
