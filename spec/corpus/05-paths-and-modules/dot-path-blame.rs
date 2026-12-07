use std::fs;
use std::io;
use std::path::Path;

pub fn load(fs: &Path) -> io::Result<String> {
    fs.read_to_string(fs)
}

pub fn size(path: &Path) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}
