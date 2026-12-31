use super::super::helpers::days_in_month;
use chrono::{Datelike, NaiveDate};

/// Shift `date` by `delta` years, clamping Feb 29 to Feb 28 in non-leap years.
pub(crate) fn shift_year(date: NaiveDate, delta: i64) -> NaiveDate {
    let Some(year) = i64::from(date.year())
        .checked_add(delta)
        .and_then(|year| i32::try_from(year).ok())
    else {
        return date;
    };
    let day = date.day().min(days_in_month(year, date.month()));
    NaiveDate::from_ymd_opt(year, date.month(), day).unwrap_or(date)
}
