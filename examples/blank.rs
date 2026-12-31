use active_support_rs::prelude::*;
use std::collections::HashMap;

fn main() {
    println!("--- Blank & Present Examples ---");

    // String blank checks
    println!("\"\".is_blank(): {}", "".is_blank());
    println!("\"   \".is_blank(): {}", "   ".is_blank());
    println!("\"hello\".is_present(): {}", "hello".is_present());
    println!("\"hello\".presence(): {:?}", "hello".presence());
    println!("\"   \".presence(): {:?}", "   ".presence());

    // Boolean blank checks
    println!("false.is_blank(): {}", false.is_blank());
    println!("true.is_present(): {}", true.is_present());

    // Option blank checks
    let some_str: Option<String> = Some("   ".to_string());
    let none_str: Option<String> = None;
    println!("Some(\"   \").is_blank(): {}", some_str.is_blank());
    println!("None.is_blank(): {}", none_str.is_blank());

    // Collections blank checks
    let empty_vec: Vec<i32> = vec![];
    let empty_map: HashMap<&str, i32> = HashMap::new();
    println!("empty_vec.is_blank(): {}", empty_vec.is_blank());
    println!("empty_map.is_blank(): {}", empty_map.is_blank());

    // Unit blank check
    println!("().is_blank(): {}", ().is_blank());
}
