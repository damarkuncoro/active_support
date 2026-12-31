use super::super::helpers::days_in_month;
use chrono::{Datelike, NaiveDate};

/// Return the last day of `date`'s quarter.
pub(crate) fn end_of_quarter(date: NaiveDate) -> NaiveDate {
    let q = (date.month() - 1) / 3;
    let last_month = q * 3 + 3;
    NaiveDate::from_ymd_opt(
        date.year(),
        last_month,
        days_in_month(date.year(), last_month),
    )
    .unwrap_or(date)
}
