use std::{fs, io};
pub fn size(path: &str) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}
