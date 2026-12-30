use chrono::{Datelike, NaiveDate};

/// Return the first day of `date`'s quarter.
pub(crate) fn beginning_of_quarter(date: NaiveDate) -> NaiveDate {
    let q = (date.month() - 1) / 3;
    NaiveDate::from_ymd_opt(date.year(), q * 3 + 1, 1).unwrap()
}
