use std::fmt::Display;

pub fn shorten<'a: 'b, 'b>(text: &'a str) -> &'b str {
    text
}

pub fn erase<T: Display + 'static>(value: T) -> Box<dyn Display> {
    Box::new(value)
}
