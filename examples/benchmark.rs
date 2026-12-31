use active_support_rs::benchmark::{measure, realtime, realtime_ms};
use std::thread::sleep;
use std::time::Duration;

fn main() {
    println!("--- Benchmark Realtime Examples ---");

    let (res, elapsed) = measure(|| {
        sleep(Duration::from_millis(15));
        100 + 200
    });
    println!(
        "measure computation result: {}, duration: {:?}",
        res, elapsed
    );

    let secs = realtime(|| {
        sleep(Duration::from_millis(10));
    });
    println!("realtime seconds: {:.4}s", secs);

    let ms = realtime_ms(|| {
        sleep(Duration::from_millis(5));
    });
    println!("realtime_ms: {:.2}ms", ms);
}
