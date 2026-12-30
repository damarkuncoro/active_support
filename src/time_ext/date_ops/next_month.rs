use chrono::{Months, NaiveDate};

/// Return the date shifted forward by `n` calendar months (clamping end-of-month).
pub(crate) fn next_month(date: NaiveDate, n: u32) -> NaiveDate {
    date.checked_add_months(Months::new(n)).unwrap_or(date)
}
