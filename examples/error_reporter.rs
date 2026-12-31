use active_support_rs::error_reporter::{DEFAULT_SOURCE, ErrorReporter, ErrorSeverity};
use serde_json::json;

fn main() {
    println!("--- ErrorReporter Examples ---");

    let reporter = ErrorReporter::new();

    // Subscribe to all reported errors
    let _sub_id = reporter.subscribe(|report| {
        println!(
            "-> Error Logged: [{:?}] {} (Source: {}, Handled: {}) Payload: {:?}",
            report.severity, report.message, report.source, report.handled, report.context
        );
    });

    // Handle an operation that might fail
    let fallback_val = reporter.handle(
        ErrorSeverity::Warning,
        json!({"user_id": 42}),
        DEFAULT_SOURCE,
        Some("default_value".to_string()),
        || -> Result<String, String> { Err("Connection timeout".to_string()) },
    );

    println!("Fallback value received: {:?}", fallback_val);
}
