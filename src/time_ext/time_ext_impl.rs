use super::helpers::{end_of_day, start_of_day};
use super::time_ops;
use super::{DateExt, TimeExt};
use chrono::{DateTime, Datelike, Duration, Months, Timelike, Utc};

impl TimeExt for DateTime<Utc> {
    fn beginning_of_day(&self) -> Self {
        start_of_day(self.date_naive())
    }
    fn end_of_day(&self) -> Self {
        end_of_day(self.date_naive())
    }
    fn middle_of_day(&self) -> Self {
        self.date_naive().and_hms_opt(12, 0, 0).unwrap().and_utc()
    }
    fn beginning_of_week(&self) -> Self {
        start_of_day(self.date_naive().beginning_of_week())
    }
    fn end_of_week(&self) -> Self {
        end_of_day(self.date_naive().end_of_week())
    }
    fn beginning_of_month(&self) -> Self {
        start_of_day(self.date_naive().beginning_of_month())
    }
    fn end_of_month(&self) -> Self {
        end_of_day(self.date_naive().end_of_month())
    }
    fn beginning_of_quarter(&self) -> Self {
        start_of_day(self.date_naive().beginning_of_quarter())
    }
    fn end_of_quarter(&self) -> Self {
        end_of_day(self.date_naive().end_of_quarter())
    }
    fn beginning_of_year(&self) -> Self {
        start_of_day(self.date_naive().beginning_of_year())
    }
    fn end_of_year(&self) -> Self {
        end_of_day(self.date_naive().end_of_year())
    }
    fn monday(&self) -> Self {
        self.beginning_of_week()
    }
    fn sunday(&self) -> Self {
        self.beginning_of_week()
            .checked_add_signed(Duration::days(6))
            .unwrap_or(*self)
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
    fn next_week(&self, n: i64) -> Self {
        Duration::try_weeks(n)
            .and_then(|delta| self.checked_add_signed(delta))
            .unwrap_or(*self)
    }
    fn prev_week(&self, n: i64) -> Self {
        Duration::try_weeks(n)
            .and_then(|delta| self.checked_sub_signed(delta))
            .unwrap_or(*self)
    }
    fn next_month(&self, n: u32) -> Self {
        self.checked_add_months(Months::new(n)).unwrap_or(*self)
    }
    fn prev_month(&self, n: u32) -> Self {
        self.checked_sub_months(Months::new(n)).unwrap_or(*self)
    }
    fn next_year(&self, n: i32) -> Self {
        self.year()
            .checked_add(n)
            .and_then(|year| self.with_year(year))
            .unwrap_or(*self)
    }
    fn prev_year(&self, n: i32) -> Self {
        self.year()
            .checked_sub(n)
            .and_then(|year| self.with_year(year))
            .unwrap_or(*self)
    }
    fn next_quarter(&self, n: u32) -> Self {
        n.checked_mul(3)
            .and_then(|months| self.checked_add_months(Months::new(months)))
            .unwrap_or(*self)
    }
    fn prev_quarter(&self, n: u32) -> Self {
        n.checked_mul(3)
            .and_then(|months| self.checked_sub_months(Months::new(months)))
            .unwrap_or(*self)
    }
    fn seconds_since_midnight(&self) -> i64 {
        self.time().num_seconds_from_midnight() as i64
    }
    fn seconds_until_end_of_day(&self) -> i64 {
        86_400 - self.seconds_since_midnight()
    }
    fn all_day(&self) -> (Self, Self) {
        (self.beginning_of_day(), self.end_of_day())
    }
    fn all_week(&self) -> (Self, Self) {
        (self.beginning_of_week(), self.end_of_week())
    }
    fn all_month(&self) -> (Self, Self) {
        (self.beginning_of_month(), self.end_of_month())
    }
    fn all_quarter(&self) -> (Self, Self) {
        (self.beginning_of_quarter(), self.end_of_quarter())
    }
    fn all_year(&self) -> (Self, Self) {
        (self.beginning_of_year(), self.end_of_year())
    }
    fn advance(
        &self,
        days: i64,
        months: i32,
        years: i32,
        hours: i64,
        minutes: i64,
        seconds: i64,
    ) -> Self {
        time_ops::advance(*self, days, months, years, hours, minutes, seconds)
    }
    fn to_fs(&self, format: &str) -> String {
        time_ops::to_fs(*self, format)
    }
}
