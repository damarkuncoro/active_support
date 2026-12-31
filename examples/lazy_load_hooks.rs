use active_support_rs::lazy_load_hooks::LazyLoadHooks;

fn main() {
    println!("--- LazyLoadHooks Examples ---");

    let hooks = LazyLoadHooks::<String>::new();

    // Register a hook before the component loads
    hooks.on_load("active_record", false, |base| {
        println!("Hook executed for active_record: base = {}", base);
    });

    // Trigger load hooks when component loads
    println!(
        "Is active_record loaded? {}",
        hooks.is_loaded("active_record")
    );
    hooks.run_load_hooks("active_record", "BaseModel".to_string());
    println!(
        "Is active_record loaded after run? {}",
        hooks.is_loaded("active_record")
    );
}
