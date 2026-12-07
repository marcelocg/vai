pub enum Result<T> {
    Done(T),
}

pub fn run() -> Result<()> {
    println!("running");
    Ok(())
}

pub fn stop() -> Result<()> {
    return Ok(());
}
