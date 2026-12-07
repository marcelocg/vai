use std::io::Write;

pub fn save(out: &mut Vec<u8>) -> std::io::Result<()> {
    out.write_all(b"data")?;
    out.flush();
    Ok(())
}
