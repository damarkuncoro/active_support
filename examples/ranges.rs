use active_support_rs::range_ext::RangeExt;

fn main() {
    println!("--- Range Extensions Examples ---");

    let range_a = 1..10;
    let range_b = 5..15;
    let range_c = 20..30;
    let inner_range = 3..7;

    println!(
        "range_a (1..10) overlaps range_b (5..15): {}",
        range_a.overlaps(&range_b)
    );
    println!(
        "range_a (1..10) overlaps range_c (20..30): {}",
        range_a.overlaps(&range_c)
    );
    println!(
        "range_a (1..10) covers range (3..7): {}",
        range_a.covers_range(&inner_range)
    );

    println!("range_a to_fs default: {}", range_a.to_fs("default"));
    println!("range_a to_fs db: {}", range_a.to_fs("db"));
}
