use chrono::{Datelike, Duration, Months, NaiveDate, Timelike, Utc};
use chrono::DateTime as ChronoDateTime;
use crate::inflections::ordinalize;
use super::TimeExt;

impl TimeExt for ChronoDateTime<Utc> {
    fn beginning_of_day(&self) -> Self {
        self.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc()
    }
    fn end_of_day(&self) -> Self {
        self.date_naive().and_hms_nano_opt(23, 59, 59, 999_999_999).unwrap().and_utc()
    }
    fn middle_of_day(&self) -> Self {
        self.date_naive().and_hms_opt(12, 0, 0).unwrap().and_utc()
    }
    fn beginning_of_week(&self) -> Self {
        let d = self.date_naive();
        let monday = d - Duration::days(d.weekday().num_days_from_monday() as i64);
        monday.and_hms_opt(0, 0, 0).unwrap().and_utc()
    }
    fn end_of_week(&self) -> Self {
        let d = self.date_naive();
        let sunday = d + Duration::days((6 - d.weekday().num_days_from_monday()) as i64);
        sunday.and_hms_nano_opt(23, 59, 59, 999_999_999).unwrap().and_utc()
    }
    fn beginning_of_month(&self) -> Self {
        let d = self.date_naive();
        NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc()
    }
    fn end_of_month(&self) -> Self {
        let d = self.date_naive();
        let next = if d.month() == 12 {
            NaiveDate::from_ymd_opt(d.year() + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(d.year(), d.month() + 1, 1).unwrap()
        };
        (next - Duration::days(1)).and_hms_nano_opt(23, 59, 59, 999_999_999).unwrap().and_utc()
    }
    fn beginning_of_quarter(&self) -> Self {
        let d = self.date_naive();
        let q = (d.month() - 1) / 3;
        let m = q * 3 + 1;
        NaiveDate::from_ymd_opt(d.year(), m, 1).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc()
    }
    fn end_of_quarter(&self) -> Self {
        let d = self.date_naive();
        let q = (d.month() - 1) / 3;
        let m = q * 3 + 3;
        let (y, nm) = if m == 12 { (d.year(), 13) } else { (d.year(), m + 1) };
        let next = if nm == 13 {
            NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(y, nm, 1).unwrap()
        };
        (next - Duration::days(1)).and_hms_nano_opt(23, 59, 59, 999_999_999).unwrap().and_utc()
    }
    fn beginning_of_year(&self) -> Self {
        NaiveDate::from_ymd_opt(self.year(), 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc()
    }
    fn end_of_year(&self) -> Self {
        NaiveDate::from_ymd_opt(self.year(), 12, 31).unwrap().and_hms_nano_opt(23, 59, 59, 999_999_999).unwrap().and_utc()
    }
    fn monday(&self) -> Self {
        self.beginning_of_week()
    }
    fn sunday(&self) -> Self {
        self.beginning_of_week() + Duration::days(6)
    }
    fn next_day(&self, n: i64) -> Self {
        *self + Duration::days(n)
    }
    fn prev_day(&self, n: i64) -> Self {
        *self - Duration::days(n)
    }
    fn next_week(&self, n: i64) -> Self {
        *self + Duration::weeks(n)
    }
    fn prev_week(&self, n: i64) -> Self {
        *self - Duration::weeks(n)
    }
    fn next_month(&self, n: u32) -> Self {
        self.checked_add_months(Months::new(n)).unwrap_or(*self)
    }
    fn prev_month(&self, n: u32) -> Self {
        self.checked_sub_months(Months::new(n)).unwrap_or(*self)
    }
    fn next_year(&self, n: i32) -> Self {
        self.with_year(self.year() + n).unwrap_or(*self)
    }
    fn prev_year(&self, n: i32) -> Self {
        self.with_year(self.year() - n).unwrap_or(*self)
    }
    fn next_quarter(&self, n: u32) -> Self {
        self.checked_add_months(Months::new(n * 3)).unwrap_or(*self)
    }
    fn prev_quarter(&self, n: u32) -> Self {
        self.checked_sub_months(Months::new(n * 3)).unwrap_or(*self)
    }
    fn seconds_since_midnight(&self) -> i64 {
        self.time().num_seconds_from_midnight() as i64
    }
    fn seconds_until_end_of_day(&self) -> i64 {
        86400 - self.seconds_since_midnight()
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
    fn advance(&self, days: i64, months: i32, years: i32, hours: i64, minutes: i64, seconds: i64) -> Self {
        let mut dt = *self;
        if years != 0 { dt = dt.with_year(dt.year() + years).unwrap_or(dt); }
        if months != 0 {
            if months > 0 { dt = dt.checked_add_months(Months::new(months as u32)).unwrap_or(dt); }
            else { dt = dt.checked_sub_months(Months::new(months.unsigned_abs())).unwrap_or(dt); }
        }
        dt = dt + Duration::days(days) + Duration::hours(hours) + Duration::minutes(minutes) + Duration::seconds(seconds);
        dt
    }
    fn to_fs(&self, format: &str) -> String {
        match format {
            "db" => self.format("%Y-%m-%d %H:%M:%S").to_string(),
            "number" => self.format("%Y%m%d%H%M%S").to_string(),
            "nsec" => self.format("%Y-%m-%d %H:%M:%S.%9f").to_string(),
            "rfc3339" | "iso8601" => self.to_rfc3339(),
            "httpdate" => self.format("%a, %d %b %Y %H:%M:%S GMT").to_string(),
            "long" => self.format("%B %d, %Y %H:%M").to_string(),
            "short" => self.format("%d %b %H:%M").to_string(),
            "long_ordinal" => {
                let month = self.format("%B").to_string();
                let day_ord = ordinalize(&self.day().to_string());
                let rest = self.format("%Y %H:%M").to_string();
                format!("{} {}, {}", month, day_ord, rest)
            }
            _ => self.to_rfc3339(),
        }
    }
}
