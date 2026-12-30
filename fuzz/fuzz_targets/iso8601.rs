#![no_main]

use active_support::{ActiveDuration, parse_iso8601};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let _ = parse_iso8601(input);
        let _ = ActiveDuration::parse(input);
    }
});