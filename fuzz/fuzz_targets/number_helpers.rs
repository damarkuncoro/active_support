#![no_main]

use active_support::number_helper;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 8 {
        return;
    }
    let number = f64::from_le_bytes(data[..8].try_into().unwrap());
    let rest = &data[8..];
    if let Ok(text) = std::str::from_utf8(rest) {
        let mut parts = text.splitn(3, '\n');
        let a = parts.next().unwrap_or("");
        let b = parts.next().unwrap_or("");
        let c = parts.next().unwrap_or("");
        let precision = a.len().min(20);

        let _ = number_helper::number_to_delimited(number, a, b);
        let _ = number_helper::number_to_rounded(number, precision);
        let _ = number_helper::number_to_percentage(number, precision);
        let _ = number_helper::number_to_human(number, precision);
        let _ = number_helper::number_to_human_size(number, precision);
        let _ = number_helper::number_to_currency(number, a, precision, b, c);
        let _ = number_helper::number_to_phone(a, !b.is_empty(), b, Some(c), None);
    }
});