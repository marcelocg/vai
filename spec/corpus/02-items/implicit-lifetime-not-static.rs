pub trait Plugin: 'static {}

pub struct Parser<'a> {
    pub src: &'a str,
}

impl Plugin for Parser<'_> {}
