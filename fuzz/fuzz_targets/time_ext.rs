#![no_main]

use active_support::prelude::*;
use chrono::NaiveDate;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let date = if data.first().is_some_and(|byte| byte & 1 == 0) {
        NaiveDate::MIN
    } else {
        NaiveDate::MAX
    };
    let delta = data
        .get(1..9)
        .and_then(|bytes| bytes.try_into().ok())
        .map(i64::from_le_bytes)
        .unwrap_or(i64::MAX);
    let _ = date.beginning_of_week();
    let _ = date.end_of_week();
    let _ = date.next_day(delta);
    let _ = date.prev_day(delta);
    let _ = date.next_year(i32::MAX);
    let _ = date.prev_year(i32::MIN);
});
