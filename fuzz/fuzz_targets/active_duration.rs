#![no_main]

use active_support::ActiveDuration;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut components = [0_i64; 7];
    for (index, chunk) in data.chunks_exact(8).take(7).enumerate() {
        components[index] = i64::from_le_bytes(chunk.try_into().unwrap());
    }
    let duration = ActiveDuration {
        years: components[0],
        months: components[1],
        weeks: components[2],
        days: components[3],
        hours: components[4],
        minutes: components[5],
        seconds: components[6],
    };
    let _ = duration.in_seconds();
    let _ = duration.to_chrono();
    let _ = duration.iso8601();
    let _ = duration + ActiveDuration::seconds(i64::MAX);
    let _ = duration - ActiveDuration::seconds(i64::MIN);
});
