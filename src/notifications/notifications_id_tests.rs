use super::Notifications;

#[test]
fn subscription_id_wraparound_skips_ids_still_in_use() {
    let bus = Notifications::new();
    {
        bus.inner.lock().unwrap().next_id = u64::MAX;
    }
    let wrapped_id = bus.subscribe(None, |_| {});
    {
        bus.inner.lock().unwrap().next_id = u64::MAX;
    }
    let next_id = bus.subscribe(None, |_| {});
    assert_ne!(wrapped_id, next_id);
    assert!(bus.unsubscribe(wrapped_id));
    assert!(bus.unsubscribe(next_id));
}
