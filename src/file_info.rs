use std::{fs, io};
pub fn size(path: &str) -> io::Result<u64> {
    Ok(fs::metadata(path)?.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_file_returns_error() {
        assert!(size("nonexistent_file_123.txt").is_err());
    }
    #[test]
    fn existing_file_has_size() {
        assert!(size("Cargo.toml").unwrap() > 0);
    }
}
pub fn modified_time(path: &str) -> io::Result<std::time::SystemTime> {
    fs::metadata(path)?.modified()
}
pub fn creation_time(path: &str) -> io::Result<std::time::SystemTime> {
    fs::metadata(path)?.created()
}
pub fn is_readonly(path: &str) -> io::Result<bool> {
    Ok(fs::metadata(path)?.permissions().readonly())
}
pub fn is_regular_file(path: &str) -> io::Result<bool> {
    Ok(fs::metadata(path)?.is_file())
}
pub fn is_directory(path: &str) -> io::Result<bool> {
    Ok(fs::metadata(path)?.is_dir())
}
