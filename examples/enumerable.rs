use active_support_rs::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct User {
    id: u32,
    name: &'static str,
    role: &'static str,
}

fn main() {
    println!("--- Enumerable Extension Examples ---");

    let numbers = [1, 2, 3, 4, 5];
    println!("sum: {}", numbers.sum());
    println!("minimum: {:?}", numbers.minimum());
    println!("maximum: {:?}", numbers.maximum());
    println!("exclude 3: {}", numbers.exclude(&3));
    println!("exclude 10: {}", numbers.exclude(&10));

    let letters = ["a", "b", "a", "c", "b", "a"];
    let counts: HashMap<&str, usize> = letters.tally();
    println!("tally: {:?}", counts);

    let users = [
        User {
            id: 1,
            name: "Alice",
            role: "admin",
        },
        User {
            id: 2,
            name: "Bob",
            role: "user",
        },
        User {
            id: 3,
            name: "Charlie",
            role: "admin",
        },
    ];

    let names: Vec<&str> = users.pluck(|u| u.name);
    println!("pluck names: {:?}", names);

    let by_id = users.index_by(|u| u.id);
    println!("index_by id: {:?}", by_id.keys());

    let grouped_by_role = users.group_by(|u| u.role);
    println!("group_by role: {:?}", grouped_by_role);
}
