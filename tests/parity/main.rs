use active_support::Inflector;
use active_support::StrExt;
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
        .args(["-Ilib", "-e", "require \"active_support\""])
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
    let actual = active_support::number_helper::number_to_currency(1234.5, "$", 2, ",", ".");
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_percentage() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_percentage(1234.5, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support::number_helper::number_to_percentage(1234.5, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_rounded() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_rounded(1234.5, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support::number_helper::number_to_rounded(1234.5, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_delimited() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_delimited(1234.5, delimiter: ",", separator: ".")"#;
    let expected = ruby_eval(code);
    let actual = active_support::number_helper::number_to_delimited(1234.5, ",", ".");
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_human_size() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_human_size(1234567, precision: 2)"#;
    let expected = ruby_eval(code);
    let actual = active_support::number_helper::number_to_human_size(1234567.0, 2);
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "requires the bundled Ruby reference and a compatible ruby"]
fn parity_number_to_phone() {
    let code = r#"require "active_support"; require "active_support/number_helper"; puts ActiveSupport::NumberHelper.number_to_phone("5551234")"#;
    let expected = ruby_eval(code);
    let actual = active_support::number_helper::number_to_phone("5551234", false, "-", None, None);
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
