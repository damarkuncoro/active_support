
/// Classify a string.
pub fn classify(s: &str) -> String {
    super::camelize(&super::singularize(s), true)
}

