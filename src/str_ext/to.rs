/// Substring up to an index.
pub fn to(s: &str, index: isize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len() as isize;
    let i = if index < 0 {
        (len + index).max(-1)
    } else {
        index.min(len - 1)
    };
    if i < 0 {
        return String::new();
    }
    chars[..=(i as usize)].iter().collect()
}
