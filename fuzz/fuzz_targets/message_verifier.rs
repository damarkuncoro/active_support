#![no_main]

use active_support::MessageVerifier;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(signed) = std::str::from_utf8(data) {
        let verifier = MessageVerifier::new("secret");
        let _ = verifier.verify(signed);
        let _ = verifier.verify_json(signed);
    }
});
