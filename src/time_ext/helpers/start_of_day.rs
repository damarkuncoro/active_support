use chrono::{DateTime, NaiveDate, Utc};

/// Return `00:00:00.000000000 UTC` on the given `NaiveDate`.
pub(crate) fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    date.and_hms_opt(0, 0, 0).unwrap().and_utc()
}
