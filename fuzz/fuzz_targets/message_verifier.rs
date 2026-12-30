#![no_main]

use active_support::MessageVerifier;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }

    // Split the input so the fuzzer can vary both the secret and the signed
    // message. This exercises HMAC setup, format parsing, hex/base64 decoding,
    // signature comparison, and JSON/UTF-8 decoding.
    let split = data.len() / 2;
    let secret = &data[..split];
    let rest = &data[split..];

    let verifier = MessageVerifier::new(secret);

    if let Ok(signed) = std::str::from_utf8(rest) {
        let _ = verifier.verify(signed);
        let _ = verifier.verify_str(signed);
        let _ = verifier.verify_json(signed);
    }
});
