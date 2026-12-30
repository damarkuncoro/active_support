use super::singularize_rules::{
    ES_STEM_SUFFIXES, EXACT_SINGULARS, SIS_PREFIXES, SUFFIX_TO_SINGULAR, UNCHANGED_SUFFIXES,
    VES_TO_F_STEMS,
};
use super::{find_irregular_singular, is_uncountable, match_case};

/// Singularize a word following Rails ActiveSupport default rules.
pub fn singularize(word: &str) -> String {
    if word.is_empty() {
        return word.to_string();
    }
    let lower = word.to_lowercase();
    if is_uncountable(&lower) {
        return word.to_string();
    }
    if let Some(irr) = find_irregular_singular(&lower) {
        return match_case(word, &irr);
    }
    let l = lower.as_str();

    if UNCHANGED_SUFFIXES.iter().any(|s| l.ends_with(s)) {
        return word.to_string();
    }
    if let Some(&(_, sing)) = EXACT_SINGULARS.iter().find(|&&(p, _)| l == p) {
        return match_case(word, sing);
    }
    if l.ends_with("sis") || l.ends_with("ses") {
        if l.starts_with("analy") {
            return match_case(word, "analysis");
        }
        for &prefix in SIS_PREFIXES {
            if l.ends_with(&format!("{}sis", prefix)) || l.ends_with(&format!("{}ses", prefix)) {
                let stem = &l[..l.len() - 3];
                return match_case(word, &format!("{}sis", stem));
            }
        }
    }
    if let Some(stem) = l.strip_suffix("ves") {
        let last = stem.chars().last();
        if last == Some('l')
            || last == Some('r')
            || VES_TO_F_STEMS.iter().any(|s| stem.ends_with(s))
        {
            return match_case(word, &format!("{}f", stem));
        }
        let before = l.chars().nth(l.chars().count().saturating_sub(4));
        if before != Some('f') {
            return match_case(word, &format!("{}fe", stem));
        }
    }
    if l.ends_with("tives") || l.ends_with("movies") {
        return match_case(word, &l[..l.len() - 1]);
    }
    if let Some(stem) = l.strip_suffix("ies") {
        let last = stem.chars().last();
        let prev2 = stem.chars().nth(stem.chars().count().saturating_sub(2));
        let qu = last == Some('q') && prev2 == Some('u');
        if let Some(c) = last {
            if qu || !"aeiou".contains(c) {
                return match_case(word, &format!("{}y", stem));
            }
        }
    }
    if l.starts_with("ax") && (l.ends_with("xes") || l.ends_with("xis")) {
        return match_case(word, "axis");
    }
    if let Some(stem) = l.strip_suffix("es") {
        if ES_STEM_SUFFIXES.iter().any(|s| stem.ends_with(s)) {
            return match_case(word, stem);
        }
    }
    if let Some(&(_, sing)) = SUFFIX_TO_SINGULAR
        .iter()
        .find(|&&(sfx, _)| l.ends_with(sfx))
    {
        return match_case(word, sing);
    }
    if let Some(stem) = l.strip_suffix("oes") {
        return match_case(word, stem);
    }
    if l.starts_with("octop") && (l.ends_with('i') || l.ends_with("us")) {
        return match_case(word, "octopus");
    }
    if l.starts_with("vir") && (l.ends_with('i') || l.ends_with("us")) {
        return match_case(word, "virus");
    }
    if l.starts_with("alias") {
        return match_case(word, "alias");
    }
    if l.starts_with("status") {
        return match_case(word, "status");
    }
    if l.ends_with('s') && !l.ends_with("ss") {
        let mut res = word.to_string();
        res.pop();
        return res;
    }
    word.to_string()
}
