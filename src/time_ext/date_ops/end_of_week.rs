use chrono::{Datelike, Duration, NaiveDate};

/// Return the Sunday of `date`'s week.
pub(crate) fn end_of_week(date: NaiveDate) -> NaiveDate {
    date + Duration::days((6 - date.weekday().num_days_from_monday()) as i64)
}
