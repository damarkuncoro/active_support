pub(crate) fn find_irregular_plural(lower: &str) -> Option<String> {
    if lower.ends_with("person") {
        let prefix = &lower[..lower.len() - 6];
        return Some(format!("{}people", prefix));
    }
    if lower.ends_with("man") && lower != "human" && lower != "german" {
        let prefix = &lower[..lower.len() - 3];
        return Some(format!("{}men", prefix));
    }
    if lower.ends_with("child") {
        let prefix = &lower[..lower.len() - 5];
        return Some(format!("{}children", prefix));
    }
    if lower == "sex" {
        return Some("sexes".to_string());
    }
    if lower == "move" {
        return Some("moves".to_string());
    }
    if lower == "zombie" {
        return Some("zombies".to_string());
    }
    None
}

pub(crate) fn find_irregular_singular(lower: &str) -> Option<String> {
    if lower.ends_with("people") {
        let prefix = &lower[..lower.len() - 6];
        return Some(format!("{}person", prefix));
    }
    if lower.ends_with("men") && lower != "specimen" {
        let prefix = &lower[..lower.len() - 3];
        return Some(format!("{}man", prefix));
    }
    if lower.ends_with("children") {
        let prefix = &lower[..lower.len() - 8];
        return Some(format!("{}child", prefix));
    }
    if lower == "sexes" {
        return Some("sex".to_string());
    }
    if lower == "moves" {
        return Some("move".to_string());
    }
    if lower == "zombies" {
        return Some("zombie".to_string());
    }
    None
}
