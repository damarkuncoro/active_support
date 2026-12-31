use active_support_rs::prelude::*;
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert("a", 1);
    map.insert("b", 2);

    let defaults = HashMap::from([("b", 20), ("c", 3)]);
    println!("reverse_merge: {:?}", map.reverse_merge(&defaults));
    println!("slice: {:?}", map.slice(&["a"]));
    println!("except: {:?}", map.except(&["a"]));
    println!("stringify_keys: {:?}", map.stringify_keys());
    println!("transform_values: {:?}", map.transform_values(|v| v * 10));
    println!(
        "assert_valid_keys: {:?}",
        map.assert_valid_keys(&["a", "b"])
    );
}
