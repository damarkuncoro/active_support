use active_support_rs::prelude::*;

fn main() {
    println!("{}", "post".pluralize());
    println!("{}", "foo_bar".camelize());
    println!("{}", "hello world".truncate(8));
    let values = [1, 2, 3, 4];
    println!("{:?}", values.to_sentence());
    println!(
        "{}",
        active_support_rs::number_helper::number_to_delimited(1_234_567.0, ",", ".")
    );
}
