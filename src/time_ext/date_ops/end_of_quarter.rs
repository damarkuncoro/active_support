use chrono::{Datelike, Duration, NaiveDate};
use super::super::helpers::next_month_start;

/// Return the last day of `date`'s quarter.
pub(crate) fn end_of_quarter(date: NaiveDate) -> NaiveDate {
    let q = (date.month() - 1) / 3;
    let last_month = q * 3 + 3;
    next_month_start(date.year(), last_month) - Duration::days(1)
}
