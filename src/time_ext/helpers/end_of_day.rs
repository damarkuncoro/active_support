use chrono::{DateTime, NaiveDate, Utc};

/// Return `23:59:59.999999999 UTC` on the given `NaiveDate`.
pub(crate) fn end_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_hms_nano_opt(23, 59, 59, 999_999_999)
        .unwrap()
        .and_utc()
}
