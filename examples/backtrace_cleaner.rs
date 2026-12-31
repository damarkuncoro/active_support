use active_support_rs::backtrace_cleaner::BacktraceCleaner;

fn main() {
    println!("--- BacktraceCleaner Examples ---");

    let mut cleaner = BacktraceCleaner::new();

    // Transform path lines
    cleaner.add_filter(|line| line.replace("/var/app/", "./"));

    // Silence framework noise
    cleaner.add_silencer(|line| line.contains("vendor/") || line.contains("internal/"));

    let raw_backtrace = vec![
        "/var/app/src/main.rs:10",
        "/var/app/vendor/crate/lib.rs:42",
        "/var/app/src/user.rs:15",
    ];

    let cleaned = cleaner.clean(&raw_backtrace);
    println!("Cleaned Backtrace:");
    for frame in &cleaned {
        println!("  - {}", frame);
    }
}
