pub trait Accept<T: 'static> {}

pub struct Parser<'a> {
    pub src: &'a str,
}

pub struct Sink {
    pub count: u32,
}

impl Accept<Parser<'_>> for Sink {}
