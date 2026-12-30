/// Indent each line with a custom pad.
pub fn indent_with(s: &str, amount: usize, pad: &str) -> String {
    let unit: String = pad.repeat(amount);
    s.lines()
        .map(|line| {
            if line.trim().is_empty() {
                line.to_string()
            } else {
                format!("{}{}", unit, line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
