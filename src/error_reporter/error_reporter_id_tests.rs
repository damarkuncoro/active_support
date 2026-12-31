use super::ErrorReporter;

#[test]
fn subscription_id_wraparound_skips_ids_still_in_use() {
    let reporter = ErrorReporter::new();
    {
        reporter.inner.lock().unwrap().next_id = u64::MAX;
    }
    let wrapped_id = reporter.subscribe(|_| {});
    {
        reporter.inner.lock().unwrap().next_id = u64::MAX;
    }
    let next_id = reporter.subscribe(|_| {});
    assert_ne!(wrapped_id, next_id);
    assert!(reporter.unsubscribe(wrapped_id));
    assert!(reporter.unsubscribe(next_id));
}
