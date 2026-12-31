use active_support_rs::security_utils::secure_compare;

fn main() {
    println!("--- SecurityUtils Examples ---");

    let secret_token = "secret_token_12345";
    let user_input_match = "secret_token_12345";
    let user_input_mismatch = "wrong_token_1234567";

    println!(
        "secure_compare match: {}",
        secure_compare(secret_token, user_input_match)
    );
    println!(
        "secure_compare mismatch: {}",
        secure_compare(secret_token, user_input_mismatch)
    );
}
