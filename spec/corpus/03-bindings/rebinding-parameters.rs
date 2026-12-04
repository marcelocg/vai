pub fn print_all(prefix: &str, names: &[&str]) {
    let prefix = prefix.trim();
    for name in names {
        let name = name.trim();
        println!("{prefix} {name}");
    }
}
