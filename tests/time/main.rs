use active_support_rs::prelude::*;
use chrono::{Datelike, NaiveDate, TimeZone, Timelike, Utc};

#[test]
fn time_validation() {
    let t = Utc::now();
    let b = t.beginning_of_day();
    assert_eq!(b.hour(), 0);
    assert_eq!(b.minute(), 0);
    let e = t.end_of_day();
    assert_eq!(e.hour(), 23);
    assert_eq!(e.minute(), 59);
    let m = t.middle_of_day();
    assert_eq!(m.hour(), 12);
    assert!(t.beginning_of_week() <= t);
    assert!(t.end_of_week() >= t);
    assert!(t.beginning_of_month().day() == 1);
    assert!(t.beginning_of_quarter().month() % 3 == 1);
    assert!(t.beginning_of_year().month() == 1);
    assert!(t.beginning_of_year().day() == 1);
    assert_eq!(t.end_of_year().month(), 12);
    assert_eq!(t.end_of_year().day(), 31);
    assert_eq!(t.monday().weekday(), chrono::Weekday::Mon);
    assert_eq!(
        t.next_day(1).date_naive(),
        t.date_naive().succ_opt().unwrap()
    );
    assert_eq!(
        t.prev_day(1).date_naive(),
        t.date_naive().pred_opt().unwrap()
    );
    assert!(t.next_week(1) > t);
    assert!(t.prev_week(1) < t);
    assert!(t.next_month(1).month() == if t.month() == 12 { 1 } else { t.month() + 1 });
    assert!(t.prev_month(1).month() == if t.month() == 1 { 12 } else { t.month() - 1 });
    assert_eq!(t.next_year(1).year(), t.year() + 1);
    assert_eq!(t.prev_year(1).year(), t.year() - 1);
    assert!(t.next_quarter(1) > t);
    assert!(t.seconds_since_midnight() >= 0);
    assert!(t.seconds_until_end_of_day() >= 0);
    assert!(t.seconds_since_midnight() + t.seconds_until_end_of_day() <= 86400);
    let (a, b2) = t.all_day();
    assert!(a <= b2);
    let (c, d) = t.all_week();
    assert!(c <= d);
    let (e2, f) = t.all_month();
    assert!(e2 <= f);
    let (g, h) = t.all_quarter();
    assert!(g <= h);
    let (i, j) = t.all_year();
    assert!(i <= j);
    let adv = t.advance(1, 1, 1, 1, 1, 1);
    assert!(adv > t);
    assert!(!t.to_fs("db").is_empty());
    assert!(!t.to_fs("rfc3339").is_empty());
    assert!(!t.to_fs("httpdate").is_empty());
    assert!(!t.to_fs("long").is_empty());
    assert!(!t.to_fs("short").is_empty());
    assert!(!t.to_fs("unknown").is_empty());
    assert!(
        t.to_fs("long_ordinal").contains("th")
            || t.to_fs("long_ordinal").contains("st")
            || t.to_fs("long_ordinal").contains("nd")
            || t.to_fs("long_ordinal").contains("rd")
    );
    assert!(!t.to_fs("long_ordinal").contains("%{d}"));
    let d = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    assert_eq!(
        d.end_of_month(),
        NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()
    );
    assert_eq!(
        d.beginning_of_month(),
        NaiveDate::from_ymd_opt(2024, 2, 1).unwrap()
    );
    assert_eq!(
        d.beginning_of_year(),
        NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
    );
    assert_eq!(
        d.end_of_year(),
        NaiveDate::from_ymd_opt(2024, 12, 31).unwrap()
    );
    assert_eq!(
        d.next_month(1),
        NaiveDate::from_ymd_opt(2024, 3, 29).unwrap()
    );
    assert_eq!(
        d.prev_month(1),
        NaiveDate::from_ymd_opt(2024, 1, 29).unwrap()
    );
    assert_eq!(
        d.next_year(1),
        NaiveDate::from_ymd_opt(2025, 2, 28).unwrap()
    );
    assert_eq!(
        d.prev_year(1),
        NaiveDate::from_ymd_opt(2023, 2, 28).unwrap()
    );
    assert_eq!(d.next_day(1), NaiveDate::from_ymd_opt(2024, 3, 1).unwrap());
    assert_eq!(d.prev_day(1), NaiveDate::from_ymd_opt(2024, 2, 28).unwrap());
    assert_eq!(d.monday(), NaiveDate::from_ymd_opt(2024, 2, 26).unwrap());
    assert_eq!(d.sunday(), NaiveDate::from_ymd_opt(2024, 3, 3).unwrap());
    assert_eq!(
        d.beginning_of_week(),
        NaiveDate::from_ymd_opt(2024, 2, 26).unwrap()
    );
    assert_eq!(
        d.end_of_week(),
        NaiveDate::from_ymd_opt(2024, 3, 3).unwrap()
    );
    assert_eq!(
        d.beginning_of_quarter(),
        NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
    );
    assert_eq!(
        d.end_of_quarter(),
        NaiveDate::from_ymd_opt(2024, 3, 31).unwrap()
    );
}

#[test]
fn calendar_overflow_falls_back_without_panicking() {
    let datetime = Utc.with_ymd_and_hms(2024, 2, 29, 12, 0, 0).unwrap();
    assert_eq!(datetime.next_quarter(u32::MAX), datetime);
    assert_eq!(datetime.prev_quarter(u32::MAX), datetime);
    assert_eq!(datetime.next_year(i32::MAX), datetime);
    assert_eq!(datetime.prev_year(i32::MIN), datetime);
    assert_eq!(datetime.advance(0, 0, i32::MAX, 0, 0, 0), datetime);

    let date = datetime.date_naive();
    assert_eq!(date.next_year(i32::MAX), date);
    assert_eq!(date.prev_year(i32::MIN), date);
}

#[test]
fn calendar_ends_work_at_chrono_max_date() {
    let max_date = NaiveDate::MAX;
    assert_eq!(max_date.end_of_month(), max_date);
    assert_eq!(max_date.end_of_quarter(), max_date);
}

#[test]
fn date_shifts_at_chrono_bounds_do_not_panic() {
    let min_date = NaiveDate::MIN;
    let max_date = NaiveDate::MAX;

    assert_eq!(min_date.prev_day(1), min_date);
    assert_eq!(max_date.next_day(1), max_date);
    assert_eq!(min_date.prev_day(i64::MAX), min_date);
    assert_eq!(max_date.next_day(i64::MAX), max_date);
    assert!(min_date.beginning_of_week() <= min_date);
    assert!(max_date.end_of_week() >= max_date);
}
