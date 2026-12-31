use active_support_rs::cache::{CacheStore, MemoryStore};
use std::time::Duration;

fn main() {
    println!("--- MemoryStore Cache Examples ---");

    let cache = MemoryStore::<String>::new();

    // Write & Read
    cache.write("user_1", "Alice".to_string());
    println!("Read user_1: {:?}", cache.read("user_1"));

    // Fetch with block fallback
    let value = cache.fetch("user_2", || "Bob".to_string());
    println!("Fetched user_2: {}", value);

    // Exist & Delete
    println!("Exist user_1: {}", cache.exist("user_1"));
    cache.delete("user_1");
    println!("Exist user_1 after delete: {}", cache.exist("user_1"));

    // Write with TTL expiration
    cache.write_with_ttl(
        "temp_key",
        "expires_fast".to_string(),
        Duration::from_millis(100),
    );
    println!("Read before expire: {:?}", cache.read("temp_key"));
    std::thread::sleep(Duration::from_millis(150));
    println!("Read after expire: {:?}", cache.read("temp_key"));
}
