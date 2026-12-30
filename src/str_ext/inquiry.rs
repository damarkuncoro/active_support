use crate::string_inquirer::StringInquirer;

/// Wrap `s` in a `StringInquirer` for clean equality checks.
///
/// Mirrors `String#inquiry` from ActiveSupport.
pub fn inquiry(s: &str) -> StringInquirer {
    StringInquirer::new(s)
}
