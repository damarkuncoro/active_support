/// Pluralize a word following Rails ActiveSupport default rules.
pub fn pluralize(word: &str) -> String {
    if word.is_empty() {
        return word.to_string();
    }
    let lower = word.to_lowercase();
    if super::is_uncountable(&lower) {
        return word.to_string();
    }
    if let Some(irr) = super::find_irregular_plural(&lower) {
        return super::match_case(word, &irr);
    }
    let l = lower.as_str();

    // ^(ax|test)is
    if l == "axis" || l == "testis" {
        let stem = &l[..l.len() - 2];
        return super::match_case(word, &format!("{}es", stem));
    }
    // (octop|vir)us
    if l.ends_with("us") && (l.starts_with("octop") || l.starts_with("vir")) {
        let stem = if l.starts_with("octop") { "octop" } else { "vir" };
        return super::match_case(word, &format!("{}i", stem));
    }
    // (octop|vir)i (already plural)
    if l.ends_with("i") && (l.starts_with("octop") || l.starts_with("vir")) {
        return word.to_string();
    }
    // (alias|status)
    if l == "alias" || l == "status" {
        return super::match_case(word, &format!("{}es", l));
    }
    // (bu)s
    if l.ends_with("bus") {
        let stem = &l[..l.len() - 1];
        return super::match_case(word, &format!("{}ses", stem));
    }
    // (buffal|tomat)o
    if l.ends_with("o") && (l.ends_with("buffalo") || l.ends_with("tomato")) {
        let stem = &l[..l.len() - 1];
        return super::match_case(word, &format!("{}oes", stem));
    }
    // ([ti])um
    if l.ends_with("um") && (l.ends_with("tum") || l.ends_with("ium")) {
        let stem = &l[..l.len() - 2];
        return super::match_case(word, &format!("{}a", stem));
    }
    // sis
    if l.ends_with("sis") {
        let stem = &l[..l.len() - 3];
        return super::match_case(word, &format!("{}ses", stem));
    }
    // (?:([^f])fe|([lr])f)
    if l.ends_with("fe") {
        let before = l.chars().nth(l.chars().count().saturating_sub(3));
        if before != Some('f') {
            let stem = &l[..l.len() - 2];
            return super::match_case(word, &format!("{}ves", stem));
        }
    }
    if l.ends_with('f') {
        let stem = &l[..l.len() - 1];
        let before = l.chars().nth(l.chars().count().saturating_sub(2));
        if before == Some('l') || before == Some('r') || stem.ends_with("lea") || stem.ends_with("shea") || stem.ends_with("thie") {
            return super::match_case(word, &format!("{}ves", stem));
        }
    }
    // (hive)
    if l.ends_with("hive") {
        return super::match_case(word, &format!("{}s", l));
    }
    // ([^aeiouy]|qu)y
    if l.ends_with('y') {
        let prev = l.chars().nth(l.chars().count().saturating_sub(2));
        let prev2 = l.chars().nth(l.chars().count().saturating_sub(3));
        let qu = prev == Some('q') && prev2 == Some('u');
        if let Some(c) = prev {
            if !qu && !"aeiou".contains(c) {
                let stem = &l[..l.len() - 1];
                return super::match_case(word, &format!("{}ies", stem));
            }
        }
    }
    // ox
    if l == "ox" {
        return super::match_case(word, "oxen");
    }
    if l == "oxen" {
        return word.to_string();
    }
    // (x|ch|ss|sh)
    if l.ends_with("x") || l.ends_with("ch") || l.ends_with("ss") || l.ends_with("sh") {
        return super::match_case(word, &format!("{}es", l));
    }
    // (matr|vert|ind)(?:ix|ex)
    for prefix in ["matr", "vert", "ind"] {
        if l.starts_with(prefix) && (l.ends_with("ix") || l.ends_with("ex")) {
            let stem = &l[..l.len() - 2];
            return super::match_case(word, &format!("{}ices", stem));
        }
    }
    // ^(m|l)ouse
    if l == "mouse" || l == "louse" {
        let c = &l[..1];
        return super::match_case(word, &format!("{}ice", c));
    }
    if l == "mice" || l == "lice" {
        return word.to_string();
    }
    // (quiz)
    if l == "quiz" {
        return super::match_case(word, "quizzes");
    }
    // default
    if l.ends_with('s') {
        return word.to_string();
    }
    super::match_case(word, &format!("{}s", l))
}
