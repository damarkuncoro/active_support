use super::irregular_rules::{EXACT_IRREGULARS, SUFFIX_IRREGULARS};

/// Look up an irregular singular form for a lowercased word.
pub(crate) fn find_irregular_singular(lower: &str) -> Option<String> {
    for &(sing, plur, _, exceptions) in SUFFIX_IRREGULARS {
        if let Some(prefix) = lower.strip_suffix(plur) {
            if !exceptions.contains(&lower) {
                return Some(format!("{}{}", prefix, sing));
            }
        }
    }
    EXACT_IRREGULARS
        .iter()
        .find(|&&(_, plur)| lower == plur)
        .map(|&(sing, _)| sing.to_string())
}
