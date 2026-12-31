use chrono::{DateTime, Datelike, Duration, Months, Utc};

/// Advance a UTC timestamp by the given calendar and clock deltas.
pub(crate) fn advance(
    dt: DateTime<Utc>,
    days: i64,
    months: i32,
    years: i32,
    hours: i64,
    minutes: i64,
    seconds: i64,
) -> DateTime<Utc> {
    let mut out = dt;
    if years != 0 {
        out = out
            .year()
            .checked_add(years)
            .and_then(|year| out.with_year(year))
            .unwrap_or(out);
    }
    if months != 0 {
        if months > 0 {
            out = out
                .checked_add_months(Months::new(months as u32))
                .unwrap_or(out);
        } else {
            out = out
                .checked_sub_months(Months::new(months.unsigned_abs()))
                .unwrap_or(out);
        }
    }
    for delta in [
        Duration::try_days(days),
        Duration::try_hours(hours),
        Duration::try_minutes(minutes),
        Duration::try_seconds(seconds),
    ]
    .into_iter()
    .flatten()
    {
        out = out.checked_add_signed(delta).unwrap_or(out);
    }
    out
}
