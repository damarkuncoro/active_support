use std::panic::{AssertUnwindSafe, catch_unwind, set_hook, take_hook};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use active_support_rs::ActiveDuration;
#[cfg(feature = "crypto")]
use active_support_rs::MessageVerifier;
use active_support_rs::cache::{CacheStore, MemoryStore};
use active_support_rs::duration::parse_iso8601;
use active_support_rs::erb_util::{html_escape_once, json_escape};
use active_support_rs::notifications::Notifications;
use active_support_rs::prelude::*;
use active_support_rs::range_ext::RangeExt;

fn main() {
    let mut failures = 0;

    macro_rules! check {
        ($label:expr, $condition:expr) => {{
            let passed = $condition;
            println!("{} {}", if passed { "PASS" } else { "FAIL" }, $label);
            if !passed {
                failures += 1;
            }
        }};
    }

    check!(
        "duplicate date units are rejected",
        parse_iso8601("P1D2D").is_err()
    );
    check!(
        "duplicate time units are rejected",
        parse_iso8601("PT1H2H").is_err()
    );
    check!("out-of-order duration units are rejected", {
        parse_iso8601("P1D2Y").is_err() && parse_iso8601("PT1S2H").is_err()
    });
    check!("malformed and overflowing durations are rejected", {
        parse_iso8601("P1DT").is_err() && parse_iso8601("P9223372036854775808Y").is_err()
    });
    check!(
        "large unsigned byte values do not wrap negative",
        u64::MAX.bytes() == i64::MAX
    );
    check!(
        "large unsigned durations saturate",
        u64::MAX.seconds() == chrono::Duration::MAX
    );
    check!(
        "extreme signed integers saturate in the correct direction",
        { i128::MIN.bytes() == i64::MIN && i128::MIN.days() == chrono::Duration::MIN }
    );
    check!("active durations saturate arithmetic without panicking", {
        let largest = ActiveDuration::years(i64::MAX);
        let sum = largest + ActiveDuration::years(1);
        let difference = ActiveDuration::years(i64::MIN) - ActiveDuration::years(1);
        sum.years == i64::MAX && difference.years == i64::MIN && largest.in_seconds() == i64::MAX
    });
    check!(
        "negative and mixed-sign durations serialize consistently",
        {
            let negative = ActiveDuration::days(-2);
            let mixed = ActiveDuration::years(1) + ActiveDuration::months(-1);
            negative.iso8601() == "-P2D" && mixed.iso8601() == "PT28927206S"
        }
    );

    let date = chrono::NaiveDate::MAX;
    check!(
        "end of maximum month is in range",
        date.end_of_month() == date
    );
    check!("quarter overflow does not panic", {
        let now = chrono::Utc::now();
        catch_unwind(|| now.next_quarter(u32::MAX)).is_ok_and(|shifted| shifted == now)
    });
    check!("minimum previous-year delta does not panic", {
        let date = chrono::NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        catch_unwind(|| date.prev_year(i32::MIN)).is_ok_and(|shifted| shifted == date)
    });
    check!("extreme day and week shifts fall back without panicking", {
        let min = chrono::NaiveDate::MIN;
        let max = chrono::NaiveDate::MAX;
        catch_unwind(|| (min.prev_day(i64::MAX), max.next_day(i64::MAX)))
            .is_ok_and(|(prev, next)| prev == min && next == max)
    });

    let min_date = chrono::NaiveDate::MIN;
    check!("minimum date month bounds remain valid", {
        let beginning = min_date.beginning_of_month();
        let end = min_date.end_of_month();
        beginning <= min_date && min_date <= end && end <= chrono::NaiveDate::MAX
    });
    check!(
        "negative numeric helpers preserve sign",
        (-3_i64).bytes() == -3
    );
    check!(
        "fractional durations retain precision",
        1.5_f64.seconds().num_milliseconds() == 1500
    );
    check!("non-finite numeric helpers do not panic", {
        catch_unwind(|| {
            let _ = f64::NAN.bytes();
            let _ = f64::INFINITY.seconds();
        })
        .is_ok()
    });
    check!("Unicode HTML entities are preserved and escaped", {
        html_escape_once("🧪 &amp; <x>") == "🧪 &amp; &lt;x&gt;"
    });
    check!("JSON script-sensitive Unicode is escaped", {
        json_escape("</script>\u{2028}") == "\\u003c/script\\u003e\\u2028"
    });
    check!("empty and reversed ranges do not overlap", {
        let reversed_start = 8;
        let reversed_end = 2;
        !(4..4).overlaps(&(0..8)) && !(reversed_start..reversed_end).overlaps(&(0..8))
    });
    check!(
        "empty ranges are not reported as covered",
        !(0..8).covers_range(&(4..4))
    );
    check!(
        "unrepresentable cache TTL does not panic or expire immediately",
        {
            let store = MemoryStore::new();
            store.write_with_ttl("long-lived", 7, std::time::Duration::MAX);
            store.read("long-lived") == Some(7)
        }
    );

    #[cfg(feature = "crypto")]
    check!("tampered verifier messages are rejected", {
        let verifier = MessageVerifier::new("bug-hunt-key");
        let mut signed = verifier.generate_str("payload");
        signed.push('x');
        verifier.verify(&signed).is_err()
    });

    let old_hook = take_hook();
    set_hook(Box::new(|_| {}));
    let alphabet = b"PTYMDHWS+-0123456789";
    let mut state = 0x9e37_79b9_u32;
    let mut parser_panicked = false;
    for _ in 0..4096 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let len = (state as usize) % 24;
        let mut candidate = String::with_capacity(len);
        for _ in 0..len {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            candidate.push(alphabet[state as usize % alphabet.len()] as char);
        }
        if catch_unwind(|| parse_iso8601(&candidate)).is_err() {
            parser_panicked = true;
            break;
        }
    }
    check!(
        "duration parser survives 4096 malformed probes",
        !parser_panicked
    );

    let bus = Notifications::new();
    let callback_calls = Arc::new(AtomicUsize::new(0));
    let callback_count = Arc::clone(&callback_calls);
    let panic_was_caught = catch_unwind(AssertUnwindSafe(|| {
        bus.subscribed(
            Some("sql"),
            move |_| {
                callback_count.fetch_add(1, Ordering::Relaxed);
            },
            || panic!("intentional bug-hunt probe"),
        );
    }))
    .is_err();
    bus.instrument("sql.query", serde_json::json!({}), || ());
    set_hook(old_hook);
    check!(
        "temporary subscription is removed after panic",
        panic_was_caught && callback_calls.load(Ordering::Relaxed) == 0
    );

    println!("{} check(s) failed", failures);
    if failures != 0 {
        std::process::exit(1);
    }
}
