use chrono::{Months, NaiveDate};

/// Return the date shifted backward by `n` calendar months (clamping end-of-month).
pub(crate) fn prev_month(date: NaiveDate, n: u32) -> NaiveDate {
    date.checked_sub_months(Months::new(n)).unwrap_or(date)
}
