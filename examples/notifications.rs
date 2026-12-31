use active_support_rs::notifications::Notifications;
use serde_json::json;

fn main() {
    println!("--- Notifications & Instrumentation Examples ---");

    let notifications = Notifications::new();

    // Subscribe to an event pattern
    let _sub_id = notifications.subscribe(Some("sql.active_record"), |event| {
        println!(
            "-> Event Received: {} (Duration: {:?}) Payload: {:?}",
            event.name, event.elapsed, event.payload
        );
    });

    // Instrument a computation
    let result = notifications.instrument(
        "sql.active_record",
        json!({"query": "SELECT * FROM users"}),
        || {
            // Simulate DB work
            std::thread::sleep(std::time::Duration::from_millis(10));
            42
        },
    );

    println!("Instrument result: {}", result);
}
