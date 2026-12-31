use std::sync::{Arc, Mutex};

use active_support_rs::error_reporter::DEFAULT_SOURCE;
use active_support_rs::{
    ActiveDuration, CallbackChain, ErrorReporter, ErrorSeverity, TagStack, parse_iso8601,
};
use serde_json::json;

#[test]
fn duration_iso8601_parser_validation() {
    let d = ActiveDuration::parse("P1Y2M3DT4H5M6S").unwrap();
    assert_eq!(d.years, 1);
    assert_eq!(d.months, 2);
    assert_eq!(d.days, 3);
    assert_eq!(d.hours, 4);
    assert_eq!(d.minutes, 5);
    assert_eq!(d.seconds, 6);
    assert_eq!(d.iso8601(), "P1Y2M3DT4H5M6S");

    let neg = parse_iso8601("-P2DT3H").unwrap();
    assert_eq!(neg.days, -2);
    assert_eq!(neg.hours, -3);

    let weeks = parse_iso8601("P3W").unwrap();
    assert_eq!(weeks.weeks, 3);

    assert!(parse_iso8601("").is_err());
    assert!(parse_iso8601("P").is_err());
    assert!(parse_iso8601("P1W2D").is_err());
    assert!(parse_iso8601("P1DT").is_err());
    assert!(parse_iso8601("1Y").is_err());
    assert!(parse_iso8601("P1D2D").is_err());
    assert!(parse_iso8601("PT1H2H").is_err());
    assert!(parse_iso8601("P1W2W").is_err());
    assert!(parse_iso8601("P1D2Y").is_err());
    assert!(parse_iso8601("PT1S2H").is_err());

    assert_eq!(ActiveDuration::days(-2).iso8601(), "-P2D");
    let mixed = ActiveDuration::years(1) + ActiveDuration::months(-1);
    assert_eq!(mixed.iso8601(), "PT28927206S");

    let max = ActiveDuration::years(i64::MAX);
    assert_eq!((max + ActiveDuration::years(1)).years, i64::MAX);
    assert_eq!(max.in_seconds(), i64::MAX);
    assert_eq!(
        (ActiveDuration::years(i64::MIN) - ActiveDuration::years(1)).years,
        i64::MIN
    );
}

#[test]
fn error_reporter_validation() {
    let reporter = ErrorReporter::new();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let cb_cap = Arc::clone(&captured);

    let sub = reporter.subscribe(move |report| {
        cb_cap.lock().unwrap().push(report.clone());
    });

    let handled = reporter.handle(
        ErrorSeverity::Warning,
        json!({"section": "admin"}),
        DEFAULT_SOURCE,
        Some("fallback"),
        || -> Result<&str, &str> { Err("boom") },
    );
    assert_eq!(handled, Some("fallback"));

    let recorded = reporter.record(
        ErrorSeverity::Error,
        json!({"job": "sync"}),
        "worker",
        || -> Result<i32, &str> { Err("fatal") },
    );
    assert_eq!(recorded, Err("fatal"));

    let reports = captured.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert!(reports[0].handled);
    assert_eq!(reports[0].severity, ErrorSeverity::Warning);
    assert_eq!(reports[0].message, "boom");
    assert!(!reports[1].handled);
    assert_eq!(reports[1].source, "worker");
    drop(reports);

    assert!(reporter.unsubscribe(sub));
    reporter.report(
        "ignored",
        false,
        ErrorSeverity::Info,
        json!({}),
        DEFAULT_SOURCE,
    );
    assert_eq!(captured.lock().unwrap().len(), 2);
}

#[test]
fn callbacks_validation() {
    let mut chain: CallbackChain<Vec<&str>> = CallbackChain::new();
    chain.before(|log| {
        log.push("before1");
        true
    });
    chain.after(|log| log.push("after1"));
    chain.after(|log| log.push("after2"));

    let mut log = Vec::new();
    let res = chain.run(&mut log, |l| {
        l.push("action");
        99
    });
    assert_eq!(res, Some(99));
    assert_eq!(log, vec!["before1", "action", "after2", "after1"]);

    let mut halting: CallbackChain<Vec<&str>> = CallbackChain::new();
    halting.before(|l| {
        l.push("halt");
        false
    });
    halting.after(|l| l.push("should_not_run"));
    let mut log2 = Vec::new();
    let res2 = halting.run(&mut log2, |l| {
        l.push("action");
        1
    });
    assert_eq!(res2, None);
    assert_eq!(log2, vec!["halt"]);
}

#[test]
fn tagged_logging_validation() {
    let mut stack = TagStack::new();
    assert_eq!(stack.format_message("hello"), "hello");
    let msg = stack.tagged(&["BCX", " ", "Jason"], |s| {
        assert_eq!(s.tags(), &["BCX".to_string(), "Jason".to_string()]);
        s.format_message("Stuff")
    });
    assert_eq!(msg, "[BCX] [Jason] Stuff");
    assert!(stack.tags().is_empty());

    assert_eq!(stack.push_tags(&["REQ-1"]), 1);
    assert_eq!(stack.format_message("Started"), "[REQ-1] Started");
    stack.clear();
    assert!(stack.tags().is_empty());
}
