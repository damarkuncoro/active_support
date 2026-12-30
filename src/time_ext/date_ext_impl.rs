use chrono::{Datelike, Duration, NaiveDate};
use super::date_ext_trait::DateExt;

impl DateExt for NaiveDate {
    fn beginning_of_month(&self) -> Self {
        NaiveDate::from_ymd_opt(self.year(), self.month(), 1).unwrap()
    }
    fn end_of_month(&self) -> Self {
        let next = if self.month() == 12 {
            NaiveDate::from_ymd_opt(self.year() + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(self.year(), self.month() + 1, 1).unwrap()
        };
        next - Duration::days(1)
    }
    fn beginning_of_quarter(&self) -> Self {
        let q = (self.month() - 1) / 3;
        let m = q * 3 + 1;
        NaiveDate::from_ymd_opt(self.year(), m, 1).unwrap()
    }
    fn end_of_quarter(&self) -> Self {
        let q = (self.month() - 1) / 3;
        let m = q * 3 + 3;
        let (y, nm) = if m == 12 { (self.year(), 13u32) } else { (self.year(), m + 1) };
        let next = if nm == 13 {
            NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
        } else {
            NaiveDate::from_ymd_opt(y, nm, 1).unwrap()
        };
        next - Duration::days(1)
    }
    fn beginning_of_year(&self) -> Self {
        NaiveDate::from_ymd_opt(self.year(), 1, 1).unwrap()
    }
    fn end_of_year(&self) -> Self {
        NaiveDate::from_ymd_opt(self.year(), 12, 31).unwrap()
    }
    fn beginning_of_week(&self) -> Self {
        *self - Duration::days(self.weekday().num_days_from_monday() as i64)
    }
    fn end_of_week(&self) -> Self {
        *self + Duration::days((6 - self.weekday().num_days_from_monday()) as i64)
    }
    fn next_month(&self, n: u32) -> Self {
        let total = self.month() as i32 + n as i32 - 1;
        let y = self.year() + total / 12;
        let m = (total % 12 + 1) as u32;
        let day = self.day().min(days_in_month(y, m));
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn prev_month(&self, n: u32) -> Self {
        let total = self.month() as i32 - n as i32 - 1;
        let y = self.year() + total.div_euclid(12);
        let m = (total.rem_euclid(12) + 1) as u32;
        let day = self.day().min(days_in_month(y, m));
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn next_year(&self, n: i32) -> Self {
        NaiveDate::from_ymd_opt(self.year() + n, self.month(), self.day().min(days_in_month(self.year()+n, self.month()))).unwrap()
    }
    fn prev_year(&self, n: i32) -> Self {
        NaiveDate::from_ymd_opt(self.year() - n, self.month(), self.day().min(days_in_month(self.year()-n, self.month()))).unwrap()
    }
    fn next_day(&self, n: i64) -> Self {
        *self + Duration::days(n)
    }
    fn prev_day(&self, n: i64) -> Self {
        *self - Duration::days(n)
    }
    fn monday(&self) -> Self {
        self.beginning_of_week()
    }
    fn sunday(&self) -> Self {
        self.end_of_week()
    }
}

fn days_in_month(y: i32, m: u32) -> u32 {
    let next = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(y, m + 1, 1).unwrap()
    };
    (next - NaiveDate::from_ymd_opt(y, m, 1).unwrap()).num_days() as u32
}
