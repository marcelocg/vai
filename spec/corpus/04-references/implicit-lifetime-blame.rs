pub struct Line<'a> {
    pub text: &'a str,
}

pub struct Printer {
    pub width: usize,
}

impl Iterator for Printer {
    type Item = Line<'_>;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}
