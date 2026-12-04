pub trait Label {
    fn label(&self) -> &'static str;
}

pub struct User {
    pub name: String,
}

impl Label for User {
    fn label<'a>(&'a self) -> &'a str {
        &self.name
    }
}
