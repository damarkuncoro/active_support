/// First n characters.
pub fn first(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    chars[..n.min(chars.len())].iter().collect()
}
