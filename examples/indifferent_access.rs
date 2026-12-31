use active_support_rs::hash_with_indifferent_access::HashWithIndifferentAccess;

fn main() {
    println!("--- HashWithIndifferentAccess Examples ---");

    let mut map = HashWithIndifferentAccess::new();
    map.insert("name", "Alice");
    map.insert("role", "admin");

    println!("Get by &str: {:?}", map.get("name"));
    println!("Contains 'role': {}", map.contains_key("role"));

    let sliced = map.slice(&["name"]);
    println!("Sliced map: {:?}", sliced);

    let except_map = map.except(&["role"]);
    println!("Except map: {:?}", except_map);
}
