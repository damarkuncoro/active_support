use super::super::helpers::days_in_month;
use chrono::{Datelike, NaiveDate};

/// Return the last day of `date`'s month.
pub(crate) fn end_of_month(date: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(
        date.year(),
        date.month(),
        days_in_month(date.year(), date.month()),
    )
    .unwrap_or(date)
}
