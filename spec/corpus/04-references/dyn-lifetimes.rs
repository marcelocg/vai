use std::fmt::Display;

pub struct Task<'a> {
    pub run: Box<dyn Fn() + 'a>,
}

pub fn boxed<'a>(text: &'a str) -> Box<dyn Display + 'a> {
    Box::new(text)
}
