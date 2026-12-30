use super::underscore;

/// Replace underscores with dashes after underscoring.
pub fn dasherize(s: &str) -> String {
    underscore(s).replace('_', "-")
}
