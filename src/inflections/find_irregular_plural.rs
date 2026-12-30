use super::irregular_rules::{EXACT_IRREGULARS, SUFFIX_IRREGULARS};

/// Look up an irregular plural form for a lowercased word.
pub(crate) fn find_irregular_plural(lower: &str) -> Option<String> {
    for &(sing, plur, exceptions, _) in SUFFIX_IRREGULARS {
        if let Some(prefix) = lower.strip_suffix(sing) {
            if !exceptions.contains(&lower) {
                return Some(format!("{}{}", prefix, plur));
            }
        }
    }
    EXACT_IRREGULARS
        .iter()
        .find(|&&(sing, _)| lower == sing)
        .map(|&(_, plur)| plur.to_string())
}
