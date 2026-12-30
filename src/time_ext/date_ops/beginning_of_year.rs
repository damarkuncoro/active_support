use chrono::{Datelike, NaiveDate};

/// Return January 1 of `date`'s year.
pub(crate) fn beginning_of_year(date: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(date.year(), 1, 1).unwrap()
}
