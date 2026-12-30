use active_support::prelude::*;

fn main() {
    let values = [1, 2, 3, 4];

    println!("second: {:?}", values.second());
    println!("last-ish second_to_last: {:?}", values.second_to_last());
    println!("many: {}", values.many());
    println!("sole: {:?}", [42].sole());
    println!("including: {:?}", values.including(&[5, 6]));
    println!("without: {:?}", values.without(&[2]));
    println!("to_sentence: {}", values.to_sentence());
    println!("compact_blank: {:?}", [0, 1, 2].compact_blank());
}
