use active_support_rs::Inflector;
use active_support_rs::ObjectExt;
use active_support_rs::StrExt;
use std::fs;
use std::process::{Command, Stdio};

fn ref_dir() -> String {
    format!(
        "{}/docs/referensi/activesupport",
        std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string())
    )
}

fn compatible_ruby(candidate: &str) -> bool {
    Command::new(candidate)
        .args([
            "-Ilib",
            "-e",
            "require \"active_support\"; require \"active_support/message_verifier\"",
        ])
        .current_dir(ref_dir())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn find_ruby() -> Option<String> {
    if let Ok(candidate) = std::env::var("RUBY") {
        if compatible_ruby(&candidate) {
            return Some(candidate);
        }
    }

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in path_var.split(':') {
            let candidate = format!("{}/ruby", dir);
            if compatible_ruby(&candidate) {
                return Some(candidate);
            }
        }
    }

    for base in [
        "/usr/local/Homebrew/Library/Homebrew/vendor/portable-ruby",
        "/opt/homebrew/Library/Homebrew/vendor/portable-ruby",
    ] {
        if let Ok(entries) = fs::read_dir(base) {
            for entry in entries.flatten() {
                let candidate = entry.path().join("bin/ruby");
                if let Some(candidate) = candidate.to_str() {
                    if compatible_ruby(candidate) {
                        return Some(candidate.to_string());
                    }
                }
            }
        }
    }

    None
}

fn ruby_bin() -> String {
    find_ruby().expect("no compatible ruby found for parity tests")
}

fn ruby_eval(code: &str) -> String {
    let output = Command::new(ruby_bin())
        .args(["-Ilib", "-e", code])
        .current_dir(ref_dir())
        .output()
        .expect("failed to run ruby");
    assert!(
        output.status.success(),
        "ruby failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_pluralize() {
    for input in ["post", "octopus", "sheep", "person"] {
        let code = format!(
            "require \"active_support\"; require \"active_support/core_ext/string\"; puts \"{}\".pluralize",
            input
        );
        let expected = ruby_eval(&code);
        assert_eq!(input.pluralize(), expected, "pluralize({})", input);
    }
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_camelize() {
    for input in ["foo_bar", "active_record", "my_xml_parser"] {
        let code = format!(
            "require \"active_support\"; require \"active_support/core_ext/string\"; puts \"{}\".camelize",
            input
        );
        let expected = ruby_eval(&code);
        assert_eq!(input.camelize(), expected, "camelize({})", input);
    }
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_currency() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_currency(1234.5, unit: "$", precision: 2, delimiter: ",", separator: ".")"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::number_helper::number_to_currency(1234.5, "$", 2, ",", ".");
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_percentage() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_percentage(1234.5, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::number_helper::number_to_percentage(1234.5, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_rounded() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_rounded(1234.5, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::number_helper::number_to_rounded(1234.5, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_delimited() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_delimited(1234.5, delimiter: ",", separator: ".")"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::number_helper::number_to_delimited(1234.5, ",", ".");
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_human_size() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_human_size(1234567, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::number_helper::number_to_human_size(1234567.0, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_phone() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_phone("5551234")"#;
    let expected = ruby_eval(code);
    let actual =
        active_support_rs::number_helper::number_to_phone("5551234", false, "-", None, None);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_upcase_first() {
    for input in ["what a lovely day", "W", ""] {
        let code = format!(
            "require \"active_support\"; require \"active_support/core_ext/string\"; puts \"{}\".upcase_first",
            input
        );
        let expected = ruby_eval(&code);
        assert_eq!(input.upcase_first(), expected, "upcase_first({})", input);
    }
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_downcase_first() {
    for input in ["If they enjoyed The Matrix", "I", ""] {
        let code = format!(
            "require \"active_support\"; require \"active_support/core_ext/string\"; puts \"{}\".downcase_first",
            input
        );
        let expected = ruby_eval(&code);
        assert_eq!(
            input.downcase_first(),
            expected,
            "downcase_first({})",
            input
        );
    }
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_squish() {
    for input in ["  foo   bar  ", "foo\n\tbar", ""] {
        let code = format!(
            "require \"active_support\"; require \"active_support/core_ext/string\"; puts \"{}\".squish",
            input
        );
        let expected = ruby_eval(&code);
        assert_eq!(input.squish(), expected, "squish({})", input);
    }
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_presence_in() {
    let values = [1, 2, 3];

    let code = r#"require "active_support"; require "active_support/core_ext/object/inclusion"; puts 2.presence_in([1, 2, 3])"#;
    let expected = ruby_eval(code);
    let actual = 2_i32
        .presence_in(&values)
        .map(|value| value.to_string())
        .unwrap_or_default();
    assert_eq!(actual, expected);

    let code = r#"require "active_support"; require "active_support/core_ext/object/inclusion"; puts 9.presence_in([1, 2, 3])"#;
    let expected = ruby_eval(code);
    let actual = 9_i32
        .presence_in(&values)
        .map(|value| value.to_string())
        .unwrap_or_default();
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_truncate() {
    let code = r#"require "active_support"; require "active_support/core_ext/string"; puts "Hello world foo".truncate(8)"#;
    let expected = ruby_eval(code);
    let actual = "Hello world foo".truncate(8);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_truncate_words() {
    let code = r#"require "active_support"; require "active_support/core_ext/string"; puts "Hello world foo".truncate_words(2)"#;
    let expected = ruby_eval(code);
    let actual = "Hello world foo".truncate_words(2);
    assert_eq!(actual, expected);
}

#[test]
#[cfg(feature = "crypto")]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_message_verifier_generate() {
    let code = r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("secret", digest: "SHA256", serializer: RawSerializer.new); puts verifier.generate("hello")"#;
    let expected = ruby_eval(code);
    let actual = active_support_rs::MessageVerifier::new("secret").generate_str("hello");
    assert_eq!(actual, expected);
}

#[test]
#[cfg(feature = "crypto")]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_message_verifier_roundtrip() {
    let ruby_message = {
        let code = r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("secret", digest: "SHA256", serializer: RawSerializer.new); puts verifier.generate("hello")"#;
        ruby_eval(code)
    };

    let rust = active_support_rs::MessageVerifier::new("secret");
    assert_eq!(rust.verify_str(&ruby_message).unwrap(), "hello");

    let rust_message = rust.generate_str("hello");
    let code = format!(
        r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("secret", digest: "SHA256", serializer: RawSerializer.new); puts verifier.verify("{}")"#,
        rust_message
    );
    assert_eq!(ruby_eval(&code), "hello");
}

#[test]
#[cfg(feature = "crypto")]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_message_verifier_wrong_key_and_tampered() {
    let ruby_message = {
        let code = r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("secret", digest: "SHA256", serializer: RawSerializer.new); puts verifier.generate("hello")"#;
        ruby_eval(code)
    };

    let wrong = active_support_rs::MessageVerifier::new("wrong");
    assert!(wrong.verify(&ruby_message).is_err());

    let mut tampered = ruby_message.clone();
    tampered.push('x');
    assert!(
        active_support_rs::MessageVerifier::new("secret")
            .verify(&tampered)
            .is_err()
    );

    let code = format!(
        r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("wrong", digest: "SHA256", serializer: RawSerializer.new); puts verifier.verified("{}").nil?"#,
        ruby_message
    );
    assert_eq!(ruby_eval(&code), "true");

    let rust_message = active_support_rs::MessageVerifier::new("secret").generate_str("hello");
    let mut rust_tampered = rust_message.clone();
    rust_tampered.push('x');
    let code = format!(
        r#"require "active_support"; require "active_support/message_verifier"; class RawSerializer; def dump(value); value; end; def load(value); value; end; end; verifier = ActiveSupport::MessageVerifier.new("secret", digest: "SHA256", serializer: RawSerializer.new); puts verifier.verified("{}").nil?"#,
        rust_tampered
    );
    assert_eq!(ruby_eval(&code), "true");
}

#[test]
#[cfg(feature = "crypto")]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_message_encryptor_roundtrip() {
    let key = [b'a'; 32];
    let ruby_encrypted = {
        let code = r#"require "active_support"; require "active_support/message_encryptor"; encryptor = ActiveSupport::MessageEncryptor.new("a" * 32, cipher: "aes-256-gcm"); puts encryptor.send(:encrypt, "hello")"#;
        ruby_eval(code)
    };

    let rust = active_support_rs::MessageEncryptor::from_key(key);
    assert_eq!(rust.decrypt_str(&ruby_encrypted).unwrap(), "hello");

    let rust_encrypted = rust.encrypt_str("hello").unwrap();
    let code = format!(
        r#"require "active_support"; require "active_support/message_encryptor"; encryptor = ActiveSupport::MessageEncryptor.new("a" * 32, cipher: "aes-256-gcm"); puts encryptor.send(:decrypt, "{}")"#,
        rust_encrypted
    );
    assert_eq!(ruby_eval(&code), "hello");
}

#[test]
#[cfg(feature = "crypto")]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_message_encryptor_wrong_key_and_tampered() {
    let key = [b'a'; 32];
    let wrong_key = [b'b'; 32];

    let ruby_encrypted = {
        let code = r#"require "active_support"; require "active_support/message_encryptor"; encryptor = ActiveSupport::MessageEncryptor.new("a" * 32, cipher: "aes-256-gcm"); puts encryptor.send(:encrypt, "hello")"#;
        ruby_eval(code)
    };

    assert!(
        active_support_rs::MessageEncryptor::from_key(wrong_key)
            .decrypt(&ruby_encrypted)
            .is_err()
    );

    let mut tampered = ruby_encrypted.clone();
    tampered.push('x');
    assert!(
        active_support_rs::MessageEncryptor::from_key(key)
            .decrypt(&tampered)
            .is_err()
    );

    let rust_encrypted = active_support_rs::MessageEncryptor::from_key(key)
        .encrypt_str("hello")
        .unwrap();
    let mut rust_tampered = rust_encrypted.clone();
    rust_tampered.push('x');

    let code = format!(
        r#"require "active_support"; require "active_support/message_encryptor"; encryptor = ActiveSupport::MessageEncryptor.new("a" * 32, cipher: "aes-256-gcm"); begin; encryptor.send(:decrypt, "{}"); rescue StandardError; puts "error"; else; puts "ok"; end"#,
        rust_tampered
    );
    assert_eq!(ruby_eval(&code), "error");

    let code = format!(
        r#"require "active_support"; require "active_support/message_encryptor"; encryptor = ActiveSupport::MessageEncryptor.new("b" * 32, cipher: "aes-256-gcm"); begin; encryptor.send(:decrypt, "{}"); rescue StandardError; puts "error"; else; puts "ok"; end"#,
        rust_encrypted
    );
    assert_eq!(ruby_eval(&code), "error");
}
