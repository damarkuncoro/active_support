use active_support_rs::callbacks::CallbackChain;

#[derive(Default)]
struct UserRecord {
    saved: bool,
    log: Vec<String>,
}

fn main() {
    println!("--- CallbackChain Examples ---");

    let mut chain = CallbackChain::new();

    // Register before & after callbacks
    chain.before(|rec: &mut UserRecord| {
        rec.log.push("Before save: validating inputs".to_string());
        true
    });

    chain.after(|rec: &mut UserRecord| {
        rec.log
            .push("After save: sending notification email".to_string());
    });

    let mut record = UserRecord::default();

    // Execute target action wrapped in callback chain
    let result = chain.run(&mut record, |rec| {
        rec.saved = true;
        rec.log.push("Target action: saving to DB".to_string());
    });

    println!("Callback execution result: {:?}", result);
    println!("Record saved: {}", record.saved);
    println!("Record execution log:");
    for entry in &record.log {
        println!("  - {}", entry);
    }
}
