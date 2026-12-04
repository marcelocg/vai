pub struct Lexer<'a> {
    src: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn next_word(&mut self) -> Option<&'a str> {
        let (word, rest) = self.src.split_once(' ')?;
        self.src = rest;
        Some(word)
    }
}

pub fn first_two<'a>(text: &'a str) -> Option<(&'a str, &'a str)> {
    let mut lexer = Lexer { src: text };
    let first = lexer.next_word()?;
    let second = lexer.next_word()?;
    Some((first, second))
}
