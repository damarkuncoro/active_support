/// Single source of truth for exact irregular `(singular, plural)` pairs.
pub(crate) const EXACT_IRREGULARS: &[(&str, &str)] = &[
    ("sex", "sexes"),
    ("move", "moves"),
    ("zombie", "zombies"),
];

/// Suffix-based irregular rules: `(singular_suffix, plural_suffix, plural_exceptions, singular_exceptions)`.
pub(crate) const SUFFIX_IRREGULARS: &[(&str, &str, &[&str], &[&str])] = &[
    ("person", "people", &[], &[]),
    ("man", "men", &["human", "german"], &["specimen"]),
    ("child", "children", &[], &[]),
];
