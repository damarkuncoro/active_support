use chrono::{Datelike, NaiveDate};

/// Return December 31 of `date`'s year.
pub(crate) fn end_of_year(date: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(date.year(), 12, 31).unwrap()
}
