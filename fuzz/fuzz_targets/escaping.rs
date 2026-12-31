#![no_main]

use active_support::erb_util::{html_escape, html_escape_once, json_escape};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let _ = html_escape(input);
        let _ = html_escape_once(input);
        let _ = json_escape(input);
    }
});
