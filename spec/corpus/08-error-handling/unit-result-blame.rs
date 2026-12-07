pub enum Result<T> {
    Done(T),
}

pub fn run() -> Result<()> {
    println!("running");
    Ok(())
}
