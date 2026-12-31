use active_support_rs::prelude::*;

fn main() {
    let values = [1, 2, 3];

    println!("is_in: {}", 2.is_in(&values));
    println!("is_in: {}", 9.is_in(&values));

    println!("presence: {:?}", "hello".presence());
    println!("presence: {:?}", "".presence());

    println!("presence_cloned: {:?}", 5_i32.presence_cloned());
    println!("presence_cloned: {:?}", 0_i32.presence_cloned());

    println!("presence_in: {:?}", 2_i32.presence_in(&values));
    println!("presence_in: {:?}", 9_i32.presence_in(&values));
}
