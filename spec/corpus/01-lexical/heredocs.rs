pub fn letter() -> &'static str {
    "Dear reader,\n\n  \"Hello\"\nBye\n"
}

pub fn greeting(name: &str) -> String {
    format!("Hi {name}\n{{{}}}\n", name.len())
}

pub fn raw() -> &'static str {
    "C:\\new #{name}\n"
}
