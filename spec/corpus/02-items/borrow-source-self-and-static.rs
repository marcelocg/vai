pub struct User {
    name: String,
}

impl User {
    pub fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    pub fn kind() -> &'static str {
        "user"
    }
}
