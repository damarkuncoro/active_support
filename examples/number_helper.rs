use active_support_rs::number_helper::*;

fn main() {
    println!("--- NumberHelper Examples ---");

    println!("Delimited: {}", number_to_delimited(1234567.89, ",", "."));
    println!(
        "Currency: {}",
        number_to_currency(1234.50, "$", 2, ",", ".")
    );
    println!("Percentage: {}", number_to_percentage(85.5, 1));
    println!(
        "Phone: {}",
        number_to_phone("5551234", false, "-", None, None)
    );
    println!("Human size: {}", number_to_human_size(1234567.0, 2));
    println!("Human format: {}", number_to_human(1234567.0, 2));
    println!("Rounded: {}", number_to_rounded(123.456, 2));
}
