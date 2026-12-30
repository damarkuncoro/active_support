use chrono::{Datelike, Duration, NaiveDate};
use super::super::helpers::next_month_start;

/// Return the last day of `date`'s month.
pub(crate) fn end_of_month(date: NaiveDate) -> NaiveDate {
    next_month_start(date.year(), date.month()) - Duration::days(1)
}
