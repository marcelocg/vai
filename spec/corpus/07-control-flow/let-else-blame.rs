pub fn port(value: Option<u16>) -> u16 {
    let Some(port) = value else {
        println!("no port");
    };
    port
}
