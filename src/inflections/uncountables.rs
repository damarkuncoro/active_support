fn uncountables() -> &'static [&'static str] {
    &[
        "equipment", "information", "rice", "money", "species", "series", "fish", "sheep", "deer",
        "moose", "swine", "trout", "salmon", "shrimp", "aircraft", "spacecraft", "hovercraft",
        "water", "blood", "grass", "mud", "sand", "news", "advice", "evidence", "furniture",
        "luggage", "baggage", "knowledge", "research", "traffic", "weather", "feedback", "jewelry",
    ]
}

pub(crate) fn is_uncountable(w: &str) -> bool {
    uncountables().contains(&w.to_lowercase().as_str())
}
