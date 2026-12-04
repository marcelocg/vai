use std::fmt::Write;

pub fn greet(name: &str) {
    println!("Hi {name}, you have {} letters", name.len());
    print!("{name}");
    eprintln!("{name}");
    println!("{{}}");
}

pub fn render(out: &mut String, name: &str) -> Result<(), std::fmt::Error> {
    write!(out, "{name}")?;
    writeln!(out, "{name}")?;
    Ok(())
}

pub fn wrap(name: &str) -> String {
    format!("<{name}>")
}

pub fn fail(name: &str) {
    panic!("no {name}");
}
