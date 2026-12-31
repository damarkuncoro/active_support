use super::date_ext_trait::DateExt;
use super::date_ops;
use chrono::{Duration, NaiveDate};

impl DateExt for NaiveDate {
    fn beginning_of_month(&self) -> Self {
        date_ops::beginning_of_month(*self)
    }
    fn end_of_month(&self) -> Self {
        date_ops::end_of_month(*self)
    }
    fn beginning_of_quarter(&self) -> Self {
        date_ops::beginning_of_quarter(*self)
    }
    fn end_of_quarter(&self) -> Self {
        date_ops::end_of_quarter(*self)
    }
    fn beginning_of_year(&self) -> Self {
        date_ops::beginning_of_year(*self)
    }
    fn end_of_year(&self) -> Self {
        date_ops::end_of_year(*self)
    }
    fn beginning_of_week(&self) -> Self {
        date_ops::beginning_of_week(*self)
    }
    fn end_of_week(&self) -> Self {
        date_ops::end_of_week(*self)
    }
    fn next_month(&self, n: u32) -> Self {
        date_ops::next_month(*self, n)
    }
    fn prev_month(&self, n: u32) -> Self {
        date_ops::prev_month(*self, n)
    }
    fn next_year(&self, n: i32) -> Self {
        date_ops::shift_year(*self, i64::from(n))
    }
    fn prev_year(&self, n: i32) -> Self {
        date_ops::shift_year(*self, -i64::from(n))
    }
    fn next_day(&self, n: i64) -> Self {
        Duration::try_days(n)
            .and_then(|delta| self.checked_add_signed(delta))
            .unwrap_or(*self)
    }
    fn prev_day(&self, n: i64) -> Self {
        Duration::try_days(n)
            .and_then(|delta| self.checked_sub_signed(delta))
            .unwrap_or(*self)
    }
    fn monday(&self) -> Self {
        self.beginning_of_week()
    }
    fn sunday(&self) -> Self {
        self.end_of_week()
    }
}
