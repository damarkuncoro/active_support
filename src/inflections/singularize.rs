/// Singularize a word following Rails ActiveSupport default rules.
pub fn singularize(word: &str) -> String {
    if word.is_empty() {
        return word.to_string();
    }
    let lower = word.to_lowercase();
    if super::is_uncountable(&lower) {
        return word.to_string();
    }
    if let Some(irr) = super::find_irregular_singular(&lower) {
        return super::match_case(word, &irr);
    }
    let l = lower.as_str();

    // (n)ews
    if l.ends_with("news") {
        return word.to_string();
    }
    // ([ti])a -> \1um
    if l == "media" {
        return super::match_case(word, "medium");
    }
    if l == "criteria" {
        return super::match_case(word, "criterion");
    }
    if l == "strata" {
        return super::match_case(word, "stratum");
    }
    if l == "curricula" {
        return super::match_case(word, "curriculum");
    }
    if l == "data" {
        return super::match_case(word, "datum");
    }
    // ((a)naly|(b)a|...)(sis|ses) -> \1sis
    if l.ends_with("sis") || l.ends_with("ses") {
        if l.starts_with("analy") {
            return super::match_case(word, "analysis");
        }
        for prefix in ["ba", "diagno", "parenthe", "progno", "synop", "the"] {
            if l.ends_with(&format!("{}sis", prefix)) || l.ends_with(&format!("{}ses", prefix)) {
                let stem = &l[..l.len() - 3];
                return super::match_case(word, &format!("{}sis", stem));
            }
        }
    }
    // (hive)s
    if l.ends_with("hives") {
        return super::match_case(word, "hive");
    }
    // ([^f])ves -> \1fe  / ([lr])ves -> \1f
    if l.ends_with("ves") {
        let stem = &l[..l.len() - 3];
        let last = stem.chars().last();
        if last == Some('l') || last == Some('r') || stem.ends_with("lea") || stem.ends_with("shea") || stem.ends_with("thie") {
            return super::match_case(word, &format!("{}f", stem));
        }
        let before = l.chars().nth(l.chars().count().saturating_sub(4));
        if before != Some('f') {
            return super::match_case(word, &format!("{}fe", stem));
        }
    }
    // (tive)s
    if l.ends_with("tives") {
        let stem = &l[..l.len() - 1];
        return super::match_case(word, stem);
    }
    // ([^aeiouy]|qu)ies -> \1y
    if l.ends_with("ies") {
        let stem = &l[..l.len() - 3];
        let last = stem.chars().last();
        let prev2 = stem.chars().nth(stem.chars().count().saturating_sub(2));
        let qu = last == Some('q') && prev2 == Some('u');
        if let Some(c) = last {
            if qu || (!"aeiou".contains(c)) {
                return super::match_case(word, &format!("{}y", stem));
            }
        }
    }
    // (s)eries
    if l.ends_with("series") {
        return word.to_string();
    }
    // (m)ovies
    if l.ends_with("movies") {
        let stem = &l[..l.len() - 1];
        return super::match_case(word, stem);
    }
    // ^(a)x[ie]s -> axis
    if l.starts_with("ax") && (l.ends_with("xes") || l.ends_with("xis")) {
        return super::match_case(word, "axis");
    }
    // (x|ch|ss|sh)es
    if l.ends_with("es") {
        let stem = &l[..l.len() - 2];
        if stem.ends_with('x') || stem.ends_with("ch") || stem.ends_with("ss") || stem.ends_with("sh") {
            return super::match_case(word, stem);
        }
    }
    // ^(m|l)ice -> \1ouse
    if l == "mice" || l == "lice" {
        let c = &l[..1];
        return super::match_case(word, &format!("{}ouse", c));
    }
    // (bus)(es)?
    if l == "bus" || l.ends_with("buses") {
        return super::match_case(word, "bus");
    }
    // (o)es
    if l.ends_with("oes") {
        let stem = &l[..l.len() - 2];
        return super::match_case(word, stem);
    }
    // (shoe)s
    if l.ends_with("shoes") {
        return super::match_case(word, "shoe");
    }
    // (cris|test)(is|es)
    if l.ends_with("crises") {
        return super::match_case(word, "crisis");
    }
    if l.ends_with("testes") || l.ends_with("tests") {
        // only testis for testes; tests -> test (default s removal) handled below
        if l.ends_with("testes") {
            return super::match_case(word, "testis");
        }
    }
    // (octop|vir)(us|i)
    if l.starts_with("octop") && (l.ends_with("i") || l.ends_with("us")) {
        return super::match_case(word, "octopus");
    }
    if l.starts_with("vir") && (l.ends_with("i") || l.ends_with("us")) {
        return super::match_case(word, "virus");
    }
    // (alias|status)(es)?
    if l.starts_with("alias") {
        return super::match_case(word, "alias");
    }
    if l.starts_with("status") {
        return super::match_case(word, "status");
    }
    // ^(ox)en
    if l.ends_with("oxen") {
        return super::match_case(word, "ox");
    }
    // (vert|ind)ices
    if l.ends_with("indices") {
        return super::match_case(word, "index");
    }
    if l.ends_with("vertices") {
        return super::match_case(word, "vertex");
    }
    // (matr)ices
    if l.ends_with("matrices") {
        return super::match_case(word, "matrix");
    }
    // (quiz)zes
    if l.ends_with("quizzes") {
        return super::match_case(word, "quiz");
    }
    // (database)s
    if l.ends_with("databases") {
        return super::match_case(word, "database");
    }
    // default: s -> ''
    if l.ends_with('s') && !l.ends_with("ss") {
        let mut res = word.to_string();
        res.pop();
        return res;
    }
    word.to_string()
}
