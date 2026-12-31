use active_support_rs::prelude::*;
use chrono::{NaiveDate, Utc};

fn main() {
    println!("--- Time & Duration Extension Examples ---");

    let now = Utc::now();
    println!("Now: {}", now.to_fs("rfc3339"));
    println!("Beginning of day: {}", now.beginning_of_day().to_fs("db"));
    println!("End of day: {}", now.end_of_day().to_fs("db"));
    println!("Middle of day: {}", now.middle_of_day().to_fs("db"));
    println!(
        "Beginning of month: {}",
        now.beginning_of_month().to_fs("db")
    );
    println!("End of month: {}", now.end_of_month().to_fs("db"));
    println!("Long ordinal format: {}", now.to_fs("long_ordinal"));

    // Relative navigation
    println!("Next day: {}", now.next_day(1).to_fs("db"));
    println!("Next week: {}", now.next_week(1).to_fs("db"));
    println!("Next month: {}", now.next_month(1).to_fs("db"));

    // DateExt on NaiveDate
    let date = NaiveDate::from_ymd_opt(2026, 2, 28).unwrap();
    println!("Date: {}", date);
    println!("Beginning of week: {}", date.beginning_of_week());
    println!("End of month: {}", date.end_of_month());
    println!("Next month: {}", date.next_month(1));

    // NumericExt Time Durations
    let five_days = 5.days();
    let ago = five_days.ago();
    let since = five_days.since(now);
    println!("5 days ago: {}", ago.to_fs("db"));
    println!("5 days since now: {}", since.to_fs("db"));
}
