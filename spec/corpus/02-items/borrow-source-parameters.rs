pub struct Parser<'a> {
    pub src: &'a str,
}

pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

pub fn parse<'a>(src: &'a str) -> Parser<'a> {
    Parser { src }
}
