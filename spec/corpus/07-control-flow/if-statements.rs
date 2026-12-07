pub fn report(errors: u32, warnings: u32) {
    if errors > 0 {
        println!("{errors} errors");
    } else if warnings > 0 {
        println!("{warnings} warnings");
    } else {
        println!("clean");
    }
}
