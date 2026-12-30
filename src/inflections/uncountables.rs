const UNCOUNTABLES: &[&str] = &[
    "equipment", "information", "rice", "money", "species", "series", "fish", "sheep", "deer",
    "moose", "swine", "trout", "salmon", "shrimp", "aircraft", "spacecraft", "hovercraft",
    "water", "blood", "grass", "mud", "sand", "news", "advice", "evidence", "furniture",
    "luggage", "baggage", "knowledge", "research", "traffic", "weather", "feedback", "jewelry",
];

/// Return true if `w` is an uncountable noun (case-insensitive).
pub(crate) fn is_uncountable(w: &str) -> bool {
    UNCOUNTABLES.contains(&w.to_lowercase().as_str())
}
