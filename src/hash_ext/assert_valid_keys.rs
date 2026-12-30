use std::collections::HashMap;

/// Validate keys against a list.
pub fn assert_valid_keys<K, V>(map: &HashMap<K, V>, valid: &[K]) -> Result<(), String>
where
    K: PartialEq + std::fmt::Display,
{
    for k in map.keys() {
        if !valid.iter().any(|v| v == k) {
            return Err(format!("Unknown key: {}", k));
        }
    }
    Ok(())
}
