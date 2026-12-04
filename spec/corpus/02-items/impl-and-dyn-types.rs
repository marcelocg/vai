use std::fmt::Display;

pub fn show(value: impl Display) -> String {
    value.to_string()
}

pub fn boxed(value: i32) -> Box<dyn Display> {
    Box::new(value)
}
