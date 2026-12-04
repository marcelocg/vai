pub struct User {
    name: String,
}

impl User {
    pub fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    pub fn without_name<'a>(&self, text: &'a str) -> &'a str {
        text.strip_prefix(self.name.as_str()).unwrap_or(text)
    }

    pub fn role(&self) -> &'static str {
        "user"
    }
}
