pub struct Search<'a, 'b> {
    text: &'a str,
    pattern: &'b str,
}

impl<'a, 'b> Search<'a, 'b> {
    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn pattern(&self) -> &'b str {
        self.pattern
    }
}
