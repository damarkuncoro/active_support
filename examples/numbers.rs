use active_support_rs::number_helper;
use active_support_rs::prelude::*;

fn main() {
    println!("bytes: {}", 2.megabytes());
    println!("ordinal: {}", 1.ordinal());
    println!("ordinalize: {}", 2.ordinalize());
    println!("is_multiple_of: {}", 10.is_multiple_of(5));
    println!("seconds duration: {:?}", 2.seconds());

    println!(
        "delimited: {}",
        number_helper::number_to_delimited(1_234_567.0, ",", ".")
    );
    println!(
        "currency: {}",
        number_helper::number_to_currency(1234.5, "$", 2, ",", ".")
    );
    println!(
        "phone: {}",
        number_helper::number_to_phone("5551234", false, "-", None, None)
    );
}
