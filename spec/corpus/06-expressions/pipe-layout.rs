pub fn loud(text: String) -> String {
    text.to_uppercase()
}

pub fn shout(name: &str) -> String {
    loud(String::from(name))
}

pub fn letters(words: &[&str]) -> usize {
    words.iter().map(|w| w.len()).sum()
}
