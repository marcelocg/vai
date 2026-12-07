use std::io::Write;

pub fn save(out: &mut Vec<u8>, lines: &[&str]) -> std::io::Result<()> {
    for line in lines {
        if line.is_empty() {
            return Ok(());
        }
        out.write_all(line.as_bytes())?;
    }
    out.flush()?;
    Ok(())
}

pub fn check(n: i32) -> Result<(), String> {
    if n < 0 {
        return Err("negative".to_string());
    }
    println!("{n}");
    Ok(())
}

pub fn finish(out: &mut Vec<u8>) -> std::io::Result<()> {
    out.write_all(b"done")?;
    return out.flush();
}
