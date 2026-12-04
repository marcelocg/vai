pub struct Parser<'a> {
    src: &'a str,
}

impl<'a> Parser<'a> {
    pub fn take_rest(&mut self) -> &'a str {
        let rest = self.src;
        self.src = "";
        rest
    }
}
