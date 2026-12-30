use chrono::{Datelike, NaiveDate};

/// Return the first day of `date`'s month.
pub(crate) fn beginning_of_month(date: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap()
}
