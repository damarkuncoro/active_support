use active_support_rs::parameter_filter::ParameterFilter;
use serde_json::json;

fn main() {
    println!("--- ParameterFilter Examples ---");

    // Configure filter for sensitive parameters
    let filter = ParameterFilter::new(vec!["password", "credit_card", "ssn"]);

    let params = json!({
        "username": "john_doe",
        "password": "secret_password123",
        "user": {
            "email": "john@example.com",
            "credit_card": "1234-5678-9012-3456"
        }
    });

    let filtered = filter.filter(&params);
    println!(
        "Filtered JSON Payload:\n{}",
        serde_json::to_string_pretty(&filtered).unwrap()
    );
}
