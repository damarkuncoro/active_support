use super::next_month_start;
use chrono::NaiveDate;

/// Return the number of days in `(year, month)`.
pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    let start = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    (next_month_start(year, month) - start).num_days() as u32
}
