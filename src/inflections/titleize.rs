use crate::internal::capitalize;
use super::underscore;

/// Titleize a string by capitalizing each underscored word and joining with spaces.
pub fn titleize(s: &str) -> String {
    underscore(s)
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|w| capitalize(&w.to_lowercase()))
        .collect::<Vec<_>>()
        .join(" ")
}
