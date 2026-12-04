pub struct Parser<'a> {
    pub src: &'a str,
}

pub struct Search<'a, 'b> {
    pub text: &'a str,
    pub pattern: &'b str,
}

impl Parser<'_> {
    pub fn is_done(&self) -> bool {
        self.src.is_empty()
    }
}

pub fn remaining(parser: &Parser<'_>) -> usize {
    parser.src.len()
}

pub fn is_found(search: &Search<'_, '_>) -> bool {
    search.text.contains(search.pattern)
}

pub fn parse<'a>(text: &'a str) -> Parser<'a> {
    Parser { src: text }
}
