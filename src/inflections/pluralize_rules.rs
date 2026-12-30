/// Exact `(singular, plural)` pairs checked before suffix rules.
pub(crate) const EXACT_PLURALS: &[(&str, &str)] = &[
    ("axis", "axes"),
    ("testis", "testes"),
    ("alias", "aliases"),
    ("status", "statuses"),
    ("ox", "oxen"),
    ("mouse", "mice"),
    ("louse", "lice"),
    ("quiz", "quizzes"),
];

/// Exact words that are already plural and should be returned unchanged.
pub(crate) const ALREADY_PLURAL: &[&str] = &["oxen", "mice", "lice"];

/// Suffix replacement rules `(suffix, replacement)`.
pub(crate) const SUFFIX_PLURALS: &[(&str, &str)] = &[
    ("bus", "buses"),
    ("buffalo", "buffaloes"),
    ("tomato", "tomatoes"),
    ("tum", "ta"),
    ("ium", "ia"),
    ("sis", "ses"),
];

/// Suffixes that take `"es"` directly.
pub(crate) const ES_SUFFIXES: &[&str] = &["x", "ch", "ss", "sh"];

/// Prefixes for `(matr|vert|ind)(ix|ex) -> \1ices`.
pub(crate) const ICES_PREFIXES: &[&str] = &["matr", "vert", "ind"];

/// Stems whose `-f` pluralizes to `-ves`.
pub(crate) const F_TO_VES_STEMS: &[&str] = &["lea", "shea", "thie"];
