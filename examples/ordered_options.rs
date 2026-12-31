use active_support_rs::ordered_options::OrderedOptions;

fn main() {
    println!("--- OrderedOptions Examples ---");

    let mut opts = OrderedOptions::new();
    opts.set("host", "localhost".to_string());
    opts.set("port", "8080".to_string());
    opts.set("ssl", "true".to_string());

    println!("Keys in insertion order: {:?}", opts.keys());
    for (k, v) in opts.iter() {
        println!("  {} => {}", k, v);
    }
}
