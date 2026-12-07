pub fn twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

pub fn run_all(tasks: Vec<Box<dyn FnMut()>>) {
    for mut task in tasks {
        task();
    }
}

pub fn run_once<F>(f: F) -> u32
where
    F: FnOnce() -> u32,
{
    f()
}
