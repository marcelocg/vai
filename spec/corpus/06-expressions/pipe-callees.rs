pub struct Report {
    lines: Vec<String>,
}

impl Report {
    pub fn add_line(&mut self, text: String, indent: usize) {
        self.lines.push(" ".repeat(indent) + &text);
    }

    pub fn add(&mut self, name: &str) {
        self.add_line(String::from(name), 2);
    }
}
