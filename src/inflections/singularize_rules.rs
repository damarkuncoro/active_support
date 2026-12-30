/// Exact `(plural, singular)` pairs checked before suffix rules.
pub(crate) const EXACT_SINGULARS: &[(&str, &str)] = &[
    ("media", "medium"),
    ("criteria", "criterion"),
    ("strata", "stratum"),
    ("curricula", "curriculum"),
    ("data", "datum"),
    ("mice", "mouse"),
    ("lice", "louse"),
    ("bus", "bus"),
];

/// Suffixes that are returned unchanged when singularizing.
pub(crate) const UNCHANGED_SUFFIXES: &[&str] = &["news", "series"];

/// Prefixes for `(ba|diagno|parenthe|progno|synop|the)(sis|ses) -> \1sis`.
pub(crate) const SIS_PREFIXES: &[&str] = &["ba", "diagno", "parenthe", "progno", "synop", "the"];

/// Suffix-to-exact-singular mappings: `(suffix, singular)`.
pub(crate) const SUFFIX_TO_SINGULAR: &[(&str, &str)] = &[
    ("hives", "hive"),
    ("buses", "bus"),
    ("shoes", "shoe"),
    ("crises", "crisis"),
    ("testes", "testis"),
    ("oxen", "ox"),
    ("indices", "index"),
    ("vertices", "vertex"),
    ("matrices", "matrix"),
    ("quizzes", "quiz"),
    ("databases", "database"),
];

/// Suffixes whose plural ends with `"es"` directly after the stem.
pub(crate) const ES_STEM_SUFFIXES: &[&str] = &["x", "ch", "ss", "sh"];

/// Stems whose `-ves` singularizes to `-f`.
pub(crate) const VES_TO_F_STEMS: &[&str] = &["lea", "shea", "thie"];
