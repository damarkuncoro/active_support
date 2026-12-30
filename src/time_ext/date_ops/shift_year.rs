use super::super::helpers::days_in_month;
use chrono::{Datelike, NaiveDate};

/// Shift `date` by `delta` years, clamping Feb 29 to Feb 28 in non-leap years.
pub(crate) fn shift_year(date: NaiveDate, delta: i32) -> NaiveDate {
    let year = date.year() + delta;
    let day = date.day().min(days_in_month(year, date.month()));
    NaiveDate::from_ymd_opt(year, date.month(), day).unwrap_or(date)
}
