pub fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

pub fn measure(name: String) -> std::thread::JoinHandle<usize> {
    std::thread::spawn(move || {
        println!("measuring {name}");
        name.len()
    })
}

pub fn tagger(tag: String) -> impl Fn(&str) -> String {
    move |text: &str| {
        let upper = text.to_uppercase();
        format!("{tag}: {upper}")
    }
}
