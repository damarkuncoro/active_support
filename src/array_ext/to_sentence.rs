/// Join elements into a sentence string.
pub fn to_sentence<T: ToString>(slice: &[T]) -> String {
    let items: Vec<String> = slice.iter().map(|x| x.to_string()).collect();
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} and {}", items[0], items[1]),
        _ => {
            let last = items.last().unwrap();
            let rest = &items[..items.len() - 1];
            format!("{}, and {}", rest.join(", "), last)
        }
    }
}
