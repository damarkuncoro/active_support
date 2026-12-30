use super::pluralize_rules::{
    ALREADY_PLURAL, ES_SUFFIXES, EXACT_PLURALS, F_TO_VES_STEMS, ICES_PREFIXES, SUFFIX_PLURALS,
};
use super::{find_irregular_plural, is_uncountable, match_case};

/// Pluralize a word following Rails ActiveSupport default rules.
pub fn pluralize(word: &str) -> String {
    if word.is_empty() {
        return word.to_string();
    }
    let lower = word.to_lowercase();
    if is_uncountable(&lower) {
        return word.to_string();
    }
    if let Some(irr) = find_irregular_plural(&lower) {
        return match_case(word, &irr);
    }
    let l = lower.as_str();

    if l.ends_with("us") && (l.starts_with("octop") || l.starts_with("vir")) {
        let stem = if l.starts_with("octop") {
            "octop"
        } else {
            "vir"
        };
        return match_case(word, &format!("{}i", stem));
    }
    if l.ends_with('i') && (l.starts_with("octop") || l.starts_with("vir")) {
        return word.to_string();
    }
    if let Some(&(_, plur)) = EXACT_PLURALS.iter().find(|&&(s, _)| l == s) {
        return match_case(word, plur);
    }
    if ALREADY_PLURAL.contains(&l) {
        return word.to_string();
    }
    for &(suffix, replacement) in SUFFIX_PLURALS {
        if let Some(prefix) = l.strip_suffix(suffix) {
            return match_case(word, &format!("{}{}", prefix, replacement));
        }
    }
    if let Some(stem) = l.strip_suffix("fe") {
        let before = stem.chars().last();
        if before != Some('f') {
            return match_case(word, &format!("{}ves", stem));
        }
    }
    if let Some(stem) = l.strip_suffix('f') {
        let before = stem.chars().last();
        if before == Some('l')
            || before == Some('r')
            || F_TO_VES_STEMS.iter().any(|s| stem.ends_with(s))
        {
            return match_case(word, &format!("{}ves", stem));
        }
    }
    if l.ends_with("hive") {
        return match_case(word, &format!("{}s", l));
    }
    if let Some(stem) = l.strip_suffix('y') {
        let prev = stem.chars().last();
        let prev2 = stem.chars().nth(stem.chars().count().saturating_sub(2));
        let qu = prev == Some('q') && prev2 == Some('u');
        if let Some(c) = prev {
            if !qu && !"aeiou".contains(c) {
                return match_case(word, &format!("{}ies", stem));
            }
        }
    }
    if ES_SUFFIXES.iter().any(|s| l.ends_with(s)) {
        return match_case(word, &format!("{}es", l));
    }
    for &prefix in ICES_PREFIXES {
        if l.starts_with(prefix) && (l.ends_with("ix") || l.ends_with("ex")) {
            let stem = &l[..l.len() - 2];
            return match_case(word, &format!("{}ices", stem));
        }
    }
    if l.ends_with('s') {
        return word.to_string();
    }
    match_case(word, &format!("{}s", l))
}
