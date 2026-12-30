
/// Build a foreign key.
pub fn foreign_key(s: &str, separate: bool) -> String {
    let base = super::underscore(&super::demodulize(s));
    if separate {
        format!("{}_id", base)
    } else {
        format!("{}id", base)
    }
}

