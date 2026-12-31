#![no_main]

use active_support::range_ext::{covers_range, overlaps, to_fs_range};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 16 {
        return;
    }
    let read = |offset| i32::from_le_bytes(data[offset..offset + 4].try_into().unwrap());
    let a = read(0)..read(4);
    let b = read(8)..read(12);
    let _ = overlaps(&a, &b);
    let _ = covers_range(&a, &b);
    let _ = to_fs_range(&a, "db");
});
