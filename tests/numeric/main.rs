use active_support_rs::prelude::*;
use chrono::Utc;

#[test]
fn numeric_validation() {
    assert_eq!(5.bytes(), 5);
    assert_eq!(5.kilobytes(), 5 * 1024);
    assert_eq!(1.megabytes(), 1024 * 1024);
    assert_eq!(1.gigabytes(), 1024 * 1024 * 1024);
    assert_eq!(2.seconds().num_seconds(), 2);
    assert_eq!(2.minutes().num_minutes(), 2);
    assert_eq!(2.hours().num_hours(), 2);
    assert_eq!(2.days().num_days(), 2);
    assert_eq!(2.weeks().num_weeks(), 2);
    assert!(2.months().num_days() > 0);
    assert!(2.years().num_days() > 0);
    let now = Utc::now();
    let ago = 10_i64.ago();
    assert!(ago < now);
    let since = 5_i64.since(now);
    assert!(since > now);
    let until = 5_i64.until(now);
    assert!(until < now);
    let d = 3.days();
    assert!(d.ago() < now);
    assert!(d.since(now) > now);
    assert!(d.until(now) < now);
    assert_eq!(1.5.kilobytes(), (1.5 * 1024.0) as i64);
    assert_eq!(10.exabytes(), i64::MAX);
    assert_eq!(1.petabytes(), 1_125_899_906_842_624);
}

#[test]
fn large_unsigned_numeric_helpers_saturate() {
    assert_eq!(u64::MAX.bytes(), i64::MAX);
    assert_eq!(u64::MAX.kilobytes(), i64::MAX);
    assert_eq!(u64::MAX.seconds(), chrono::Duration::MAX);
    assert_eq!(u64::MAX.years(), chrono::Duration::MAX);
    assert_eq!(i64::MAX.seconds(), chrono::Duration::MAX);
    assert_eq!(i64::MIN.seconds(), chrono::Duration::MIN);
    assert_eq!(i128::MIN.bytes(), i64::MIN);
    assert_eq!(i128::MIN.days(), chrono::Duration::MIN);
}
