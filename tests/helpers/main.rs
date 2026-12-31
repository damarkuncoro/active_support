use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use active_support_rs::{
    Deprecation, EnvironmentInquirer, ErrorReporter, ErrorSeverity, EventReporter,
    ExecutionContext, FileUpdateChecker, LazyLoadHooks, measure, realtime, realtime_ms, to_query,
    to_query_with_namespace,
};
use serde_json::json;

#[test]
fn to_query_validation() {
    let q = to_query(&json!({ "name": "David", "nationality": "Danish" }));
    assert_eq!(q, "name=David&nationality=Danish");

    let ns = to_query_with_namespace(&json!({ "name": "Alice Smith", "empty": {} }), Some("user"));
    assert_eq!(ns, "user%5Bname%5D=Alice+Smith");

    let arr = to_query(&json!({ "hobbies": ["Rails", "coding"] }));
    assert_eq!(arr, "hobbies%5B%5D=Rails&hobbies%5B%5D=coding");

    let null_q = to_query(&json!({ "empty_flag": null }));
    assert_eq!(null_q, "empty_flag");
}

#[test]
fn environment_inquirer_validation() {
    let dev = EnvironmentInquirer::new("development").unwrap();
    assert!(dev.is_development());
    assert!(dev.is_local());
    assert!(!dev.is_production());
    assert!(dev.is("development"));

    let prod = EnvironmentInquirer::new("production").unwrap();
    assert!(prod.is_production());
    assert!(!prod.is_local());

    assert!(EnvironmentInquirer::new("local").is_err());
}

#[test]
fn execution_context_and_deprecation_validation() {
    let ctx = ExecutionContext::new();
    ctx.set("user_id", json!(1));
    let inside = ctx.with_values(&[("user_id", json!(2)), ("role", json!("admin"))], || {
        assert_eq!(ctx.get("role"), Some(json!("admin")));
        ctx.get("user_id")
    });
    assert_eq!(inside, Some(json!(2)));
    assert_eq!(ctx.get("user_id"), Some(json!(1)));
    assert_eq!(ctx.get("role"), None);

    let dep = Deprecation::new("2.0", "MyLib");
    let warnings = Arc::new(Mutex::new(Vec::<String>::new()));
    let w_cb = Arc::clone(&warnings);
    dep.on_warn(move |msg| w_cb.lock().unwrap().push(msg.to_string()));

    let msg = dep.warn("old_method is deprecated");
    assert!(msg.contains("MyLib 2.0"));
    dep.silence(|| {
        dep.warn("should be silenced");
    });
    assert!(!dep.is_silenced());
    assert_eq!(warnings.lock().unwrap().len(), 1);
}

#[test]
fn benchmark_validation() {
    let (val, dur) = measure(|| {
        thread::sleep(Duration::from_millis(5));
        123
    });
    assert_eq!(val, 123);
    assert!(dur >= Duration::from_millis(4));

    let secs = realtime(|| thread::sleep(Duration::from_millis(2)));
    assert!(secs >= 0.001);
    let ms = realtime_ms(|| thread::sleep(Duration::from_millis(2)));
    assert!(ms >= 1.0);
}

#[test]
fn lazy_load_hooks_validation() {
    let hooks: LazyLoadHooks<String> = LazyLoadHooks::new();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));

    let s1 = Arc::clone(&seen);
    hooks.on_load("db", true, move |cfg| {
        s1.lock().unwrap().push(format!("once:{}", cfg));
    });
    assert!(!hooks.is_loaded("db"));

    hooks.run_load_hooks("db", "pg".to_string());
    assert!(hooks.is_loaded("db"));
    hooks.run_load_hooks("db", "sqlite".to_string());

    // Hook registered after load runs immediately.
    let s2 = Arc::clone(&seen);
    hooks.on_load("db", true, move |cfg| {
        s2.lock().unwrap().push(format!("late:{}", cfg));
    });

    assert_eq!(
        *seen.lock().unwrap(),
        vec!["once:pg".to_string(), "late:pg".to_string()]
    );
}

#[test]
fn file_update_checker_validation() {
    let dir = std::env::temp_dir().join(format!("as_fuc_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("config.txt");
    std::fs::write(&file, b"v1").unwrap();

    let mut checker = FileUpdateChecker::new([file.clone()]);
    assert!(!checker.is_updated());
    assert_eq!(checker.execute_if_updated(|| 1), None);

    let new_file = dir.join("extra.txt");
    let mut checker2 = FileUpdateChecker::new([file.clone(), new_file.clone()]);
    std::fs::write(&new_file, b"added").unwrap();
    assert!(checker2.is_updated());
    assert_eq!(checker2.execute_if_updated(|| "reloaded"), Some("reloaded"));
    assert!(!checker2.is_updated());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn event_reporter_validation() {
    let reporter = EventReporter::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let cb_events = Arc::clone(&events);

    let id = reporter.subscribe(move |rec| {
        cb_events.lock().unwrap().push(rec.clone());
    });

    reporter.set_context("request_id", json!("abc-123"));
    reporter.notify("user_created", json!({"id": 7}));
    assert!(reporter.unsubscribe(id));
    reporter.notify("ignored", json!({}));

    let captured = events.lock().unwrap();
    assert_eq!(captured.len(), 1);
    assert_eq!(captured[0].name, "user_created");
    assert_eq!(captured[0].payload["id"], 7);
    assert_eq!(captured[0].context["request_id"], "abc-123");
    assert!(captured[0].timestamp_nanos > 0);
}

#[test]
fn reporter_callback_panics_do_not_poison_subscriptions() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let events = EventReporter::new();
    events.subscribe(|_| panic!("event listener failed"));
    assert!(catch_unwind(AssertUnwindSafe(|| events.notify("event", json!({})))).is_err());
    let event_id = events.subscribe(|_| {});
    assert!(events.unsubscribe(event_id));

    let errors = ErrorReporter::new();
    errors.subscribe(|_| panic!("error listener failed"));
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            errors.report("failure", false, ErrorSeverity::Error, json!({}), "test");
        }))
        .is_err()
    );
    let error_id = errors.subscribe(|_| {});
    assert!(errors.unsubscribe(error_id));
}

#[test]
fn concurrent_event_subscriptions_receive_distinct_ids() {
    use std::collections::HashSet;

    let reporter = EventReporter::new();
    let workers = (0..8)
        .map(|_| {
            let reporter = reporter.clone();
            thread::spawn(move || reporter.subscribe(|_| {}))
        })
        .collect::<Vec<_>>();
    let ids = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect::<HashSet<_>>();
    assert_eq!(ids.len(), 8);
}
