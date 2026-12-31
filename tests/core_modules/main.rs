use std::sync::{Arc, Mutex};
use std::time::Duration;

use active_support_rs::parameter_filter::FILTERED;
use active_support_rs::{
    ActiveDuration, BacktraceCleaner, CacheStore, MemoryStore, Notifications, ParameterFilter,
    atomic_write,
};
use serde_json::json;

#[test]
fn parameter_filter_validation() {
    let filter = ParameterFilter::new(["password", "credit_card.code"]);
    let input = json!({
        "user": "alice",
        "password": "secret",
        "PasswordConfirm": "secret",
        "credit_card": { "number": "4111", "code": "999" },
        "file": { "code": "abc" },
        "nested": [{ "password": "pw" }]
    });
    let out = filter.filter(&input);
    assert_eq!(out["user"], "alice");
    assert_eq!(out["password"], FILTERED);
    assert_eq!(out["PasswordConfirm"], FILTERED);
    assert_eq!(out["credit_card"]["number"], "4111");
    assert_eq!(out["credit_card"]["code"], FILTERED);
    assert_eq!(out["file"]["code"], "abc");
    assert_eq!(out["nested"][0]["password"], FILTERED);

    let custom = ParameterFilter::with_mask(["token"], "***");
    assert_eq!(custom.filter_param("api_token", &json!("xyz")), "***");
    assert_eq!(custom.filter_param("name", &json!("ok")), "ok");
}

#[test]
fn backtrace_cleaner_validation() {
    let mut bc = BacktraceCleaner::new();
    bc.add_filter(|line| line.strip_prefix("/app/").unwrap_or(line).to_string());
    bc.add_silencer(|line| line.contains("vendor/"));

    let raw = [
        "/app/src/main.rs:10",
        "/app/vendor/dep/lib.rs:5",
        "/app/src/handler.rs:42",
    ];
    assert_eq!(
        bc.clean(&raw),
        vec![
            "src/main.rs:10".to_string(),
            "src/handler.rs:42".to_string()
        ]
    );
    assert_eq!(bc.noise(&raw), vec!["vendor/dep/lib.rs:5".to_string()]);

    bc.remove_silencers();
    assert_eq!(bc.clean(&raw).len(), 3);
    bc.remove_filters();
    assert_eq!(
        bc.clean_frame("/app/src/main.rs:10"),
        Some("/app/src/main.rs:10".to_string())
    );
}

#[test]
fn notifications_validation() {
    let bus = Notifications::new();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_cb = Arc::clone(&seen);

    let id = bus.subscribe(Some("sql."), move |ev| {
        seen_cb.lock().unwrap().push(ev.name.clone());
    });

    let val = bus.instrument("sql.active_record", json!({"query": "SELECT 1"}), || 42);
    assert_eq!(val, 42);
    bus.instrument("http.request", json!({}), || ());
    assert_eq!(*seen.lock().unwrap(), vec!["sql.active_record".to_string()]);

    assert!(bus.unsubscribe(id));
    bus.instrument("sql.active_record", json!({}), || ());
    assert_eq!(seen.lock().unwrap().len(), 1);

    let temp_seen = Arc::new(Mutex::new(0usize));
    let temp_cb = Arc::clone(&temp_seen);
    bus.subscribed(
        None,
        move |ev| {
            assert!(ev.duration_ms() >= 0.0);
            *temp_cb.lock().unwrap() += 1;
        },
        || {
            bus.instrument("render.view", json!({}), || ());
        },
    );
    assert_eq!(*temp_seen.lock().unwrap(), 1);
    bus.instrument("render.view", json!({}), || ());
    assert_eq!(*temp_seen.lock().unwrap(), 1);
}

#[test]
fn subscribed_unsubscribes_after_panic() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::atomic::{AtomicUsize, Ordering};

    let bus = Notifications::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let callback_calls = Arc::clone(&calls);

    let panic_result = catch_unwind(AssertUnwindSafe(|| {
        bus.subscribed(
            Some("sql"),
            move |_| {
                callback_calls.fetch_add(1, Ordering::Relaxed);
            },
            || panic!("instrumented work failed"),
        );
    }));
    assert!(panic_result.is_err());

    bus.instrument("sql.query", json!({}), || ());
    assert_eq!(calls.load(Ordering::Relaxed), 0);
}

#[test]
fn cache_memory_store_validation() {
    let store: MemoryStore<String> = MemoryStore::new();
    assert!(store.is_empty());
    assert_eq!(store.read("k"), None);

    store.write("k", "v".to_string());
    assert!(store.exist("k"));
    assert_eq!(store.read("k"), Some("v".to_string()));

    let fetched = store.fetch("computed", || "hello".to_string());
    assert_eq!(fetched, "hello");
    assert_eq!(store.fetch("computed", || "other".to_string()), "hello");

    store.write_with_ttl("temp", "expired on read".to_string(), Duration::ZERO);
    assert_eq!(store.read("temp"), None);

    store.write_with_ttl("temp2", "expired on cleanup".to_string(), Duration::ZERO);
    let entries_before_cleanup = store.len();
    store.cleanup();
    assert_eq!(store.len(), entries_before_cleanup - 1);
    assert!(!store.exist("temp2"));

    store.write_with_ttl("long-lived", "value".to_string(), Duration::MAX);
    assert_eq!(store.read("long-lived"), Some("value".to_string()));

    assert!(store.delete("k"));
    assert!(!store.delete("missing"));
    store.clear();
    assert!(store.is_empty());
}

#[test]
fn duration_and_file_atomic_validation() {
    let d = ActiveDuration::years(1)
        + ActiveDuration::months(2)
        + ActiveDuration::days(3)
        + ActiveDuration::hours(4)
        + ActiveDuration::minutes(5)
        + ActiveDuration::seconds(6);
    assert_eq!(d.iso8601(), "P1Y2M3DT4H5M6S");
    assert_eq!(ActiveDuration::default().iso8601(), "PT0S");
    assert_eq!(ActiveDuration::weeks(2).iso8601(), "P2W");
    assert_eq!(
        (ActiveDuration::weeks(1) + ActiveDuration::days(2)).iso8601(),
        "P9D"
    );
    assert_eq!(ActiveDuration::hours(2).in_minutes(), 120.0);
    assert_eq!(ActiveDuration::days(1).in_hours(), 24.0);
    assert_eq!(ActiveDuration::hours(12).in_days(), 0.5);
    assert_eq!(ActiveDuration::days(-2).iso8601(), "-P2D");
    assert_eq!(
        (ActiveDuration::years(1) + ActiveDuration::months(-1)).iso8601(),
        "PT28927206S"
    );

    let now = chrono::Utc::now();
    assert!(ActiveDuration::minutes(5).ago() < now);
    assert!(ActiveDuration::minutes(5).since(now) > now);
    assert!(ActiveDuration::minutes(5).until(now) < now);

    let dir = std::env::temp_dir().join(format!("as_atomic_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.txt");
    atomic_write(&path, b"hello atomic").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello atomic");
    atomic_write(&path, b"updated").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"updated");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn atomic_write_failure_path() {
    let dir = std::env::temp_dir().join(format!("as_atomic_fail_{}", std::process::id()));
    let path = dir.join("sample.txt");
    assert!(atomic_write(&path, b"x").is_err());
}
