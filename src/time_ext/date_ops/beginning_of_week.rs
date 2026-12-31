use chrono::{Datelike, Duration, NaiveDate};

/// Return the Monday of `date`'s week.
pub(crate) fn beginning_of_week(date: NaiveDate) -> NaiveDate {
    date.checked_sub_signed(Duration::days(date.weekday().num_days_from_monday() as i64))
        .unwrap_or(date)
}
