/// Substring from an index.
pub fn from(s: &str, index: isize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len() as isize;
    let i = if index < 0 {
        (len + index).max(0)
    } else {
        index.min(len)
    } as usize;
    if i >= chars.len() {
        return String::new();
    }
    chars[i..].iter().collect()
}
