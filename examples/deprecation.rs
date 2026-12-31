use active_support_rs::deprecation::Deprecation;

fn main() {
    println!("--- Deprecation Warning Examples ---");

    let deprecation = Deprecation::new("1.0.0", "active_support");

    // Emit deprecation warning
    deprecation.warn("old_method() is deprecated, use new_method() instead");

    // Silence deprecation warnings inside a block
    deprecation.silence(|| {
        println!("Inside silence block: warnings are suppressed.");
        deprecation.warn("This warning will be suppressed");
    });

    println!("Outside silence block.");
}
