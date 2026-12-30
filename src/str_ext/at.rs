/// Character at an index.
pub fn at(s: &str, index: isize) -> Option<String> {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len() as isize;
    let i = if index < 0 { len + index } else { index };
    if i < 0 || i >= len {
        None
    } else {
        Some(chars[i as usize].to_string())
    }
}
