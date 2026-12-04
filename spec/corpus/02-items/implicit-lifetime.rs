pub struct Parser<'a> {
    pub file: &'a str,
    pub src: &'a str,
}

pub enum Token<'a> {
    Word(&'a str),
    Eof,
}

impl Parser<'_> {
    pub fn remaining(&self) -> usize {
        self.src.len()
    }
}
