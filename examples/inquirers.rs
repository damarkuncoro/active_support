use active_support_rs::array_inquirer::ArrayInquirer;
use active_support_rs::environment_inquirer::EnvironmentInquirer;
use active_support_rs::string_inquirer::StringInquirer;

fn main() {
    println!("--- Inquirers Examples ---");

    // StringInquirer
    let env = StringInquirer::new("production");
    println!("Is production? {}", env.is("production"));
    println!("Is development? {}", env.is("development"));

    // EnvironmentInquirer
    let app_env = EnvironmentInquirer::new("development").expect("Valid environment");
    println!("Is development? {}", app_env.is_development());
    println!("Is production? {}", app_env.is_production());
    println!("Is test? {}", app_env.is_test());

    // ArrayInquirer
    let roles = ArrayInquirer::new(vec!["admin".to_string(), "editor".to_string()]);
    println!("Has admin? {}", roles.is("admin"));
    println!("Has viewer? {}", roles.is("viewer"));
    println!(
        "Any of [viewer, editor]? {}",
        roles.any_of(&["viewer", "editor"])
    );
}
