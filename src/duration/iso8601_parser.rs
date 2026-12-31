use std::collections::HashSet;
use std::fmt;

use super::ActiveDuration;

/// Error returned when parsing an invalid ISO 8601 duration string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ISO8601ParseError(pub String);

impl fmt::Display for ISO8601ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for ISO8601ParseError {}

/// Parse an ISO 8601 duration string (e.g. `"P1Y2M3DT4H5M6S"`, `"-P2D"`, `"P2W"`)
/// into an `ActiveDuration`.
///
/// Mirrors `ActiveSupport::Duration::ISO8601Parser`.
pub fn parse_iso8601(input: &str) -> Result<ActiveDuration, ISO8601ParseError> {
    let err = |reason: &str| {
        if reason.is_empty() {
            ISO8601ParseError(format!("Invalid ISO 8601 duration: {:?}", input))
        } else {
            ISO8601ParseError(format!("Invalid ISO 8601 duration: {:?} {}", input, reason))
        }
    };

    if input.is_empty() {
        return Err(err("is empty duration"));
    }

    let (sign, rest) = if let Some(r) = input.strip_prefix('-') {
        (-1i64, r)
    } else if let Some(r) = input.strip_prefix('+') {
        (1i64, r)
    } else {
        (1i64, input)
    };

    let mut rest = rest.strip_prefix('P').ok_or_else(|| err(""))?;
    let mut in_time = false;
    let mut has_any = false;
    let mut has_time = false;
    let mut has_date_non_week = false;
    let mut has_week = false;
    let mut seen_units = HashSet::new();
    let mut last_date_order = None;
    let mut last_time_order = None;
    let mut d = ActiveDuration::default();

    while !rest.is_empty() {
        if !in_time {
            if let Some(after_t) = rest.strip_prefix('T') {
                in_time = true;
                rest = after_t;
                continue;
            }
        }

        // Parse optional leading '-' followed by digits (integer components).
        let num_end = rest
            .char_indices()
            .take_while(|(idx, c)| c.is_ascii_digit() || (*idx == 0 && *c == '-'))
            .last()
            .map(|(idx, c)| idx + c.len_utf8())
            .ok_or_else(|| err(""))?;

        let num_str = &rest[..num_end];
        let val: i64 = num_str.parse().map_err(|_| err(""))?;
        let after_num = &rest[num_end..];

        let unit = after_num.chars().next().ok_or_else(|| err(""))?;
        rest = &after_num[unit.len_utf8()..];

        let order = match (in_time, unit) {
            (false, 'W') => 0,
            (false, 'Y') => 1,
            (false, 'M') => 2,
            (false, 'D') => 3,
            (true, 'H') => 1,
            (true, 'M') => 2,
            (true, 'S') => 3,
            _ => return Err(err("")),
        };
        let last_order = if in_time {
            &mut last_time_order
        } else {
            &mut last_date_order
        };
        if last_order.is_some_and(|last| order <= last) {
            return Err(err("components are out of order"));
        }
        *last_order = Some(order);

        if !seen_units.insert((in_time, unit)) {
            return Err(err("contains a duplicate component"));
        }

        let signed = val.checked_mul(sign).ok_or_else(|| err("overflow"))?;
        has_any = true;

        if in_time {
            has_time = true;
            match unit {
                'H' => d.hours = signed,
                'M' => d.minutes = signed,
                'S' => d.seconds = signed,
                _ => return Err(err("")),
            }
        } else {
            match unit {
                'Y' => {
                    has_date_non_week = true;
                    d.years = signed;
                }
                'M' => {
                    has_date_non_week = true;
                    d.months = signed;
                }
                'D' => {
                    has_date_non_week = true;
                    d.days = signed;
                }
                'W' => {
                    has_week = true;
                    d.weeks = signed;
                }
                _ => return Err(err("")),
            }
        }
    }

    if !has_any {
        return Err(err("is empty duration"));
    }
    if has_week && has_date_non_week {
        return Err(err("mixing weeks with other date parts not allowed"));
    }
    if in_time && !has_time {
        return Err(err("time part marker is present but time part is empty"));
    }

    Ok(d)
}
