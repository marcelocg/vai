pub trait Choose {
    fn choose<'a>(&self, left: &'a str, right: &str) -> &'a str;
}

pub struct Chooser {
    pub count: u32,
}

impl Choose for Chooser {
    fn choose<'a>(&self, _left: &str, right: &'a str) -> &'a str {
        right
    }
}
