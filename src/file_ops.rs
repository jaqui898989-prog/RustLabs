use std::{fs, io};
pub fn copy_file(source: &str, destination: &str) -> io::Result<u64> {
    fs::copy(source, destination)
}
pub fn move_file(source: &str, destination: &str) -> io::Result<()> {
    fs::rename(source, destination)
}
pub fn create_directory(path: &str) -> io::Result<()> {
    fs::create_dir_all(path)
}
pub fn file_exists(path: &str) -> bool {
    std::path::Path::new(path).is_file()
}
pub fn directory_exists(path: &str) -> bool {
    std::path::Path::new(path).is_dir()
}
pub fn read_text(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}
pub fn write_text(path: &str, content: &str) -> io::Result<()> {
    fs::write(path, content)
}
pub fn append_text(path: &str, content: &str) -> io::Result<()> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(content.as_bytes())
}
pub fn count_lines(path: &str) -> io::Result<usize> {
    Ok(fs::read_to_string(path)?.lines().count())
}
pub fn count_words(path: &str) -> io::Result<usize> {
    Ok(fs::read_to_string(path)?.split_whitespace().count())
}
pub fn count_characters(path: &str) -> io::Result<usize> {
    Ok(fs::read_to_string(path)?.chars().count())
}
pub fn search_text(path: &str, query: &str) -> io::Result<Vec<String>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .filter(|line| line.contains(query))
        .map(String::from)
        .collect())
}
pub fn find_files(path: &str, extension: &str) -> Vec<std::path::PathBuf> {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_type().is_file()
                && e.path().extension().and_then(|x| x.to_str()) == Some(extension)
        })
        .map(|e| e.into_path())
        .collect()
}
pub fn directory_size(path: &str) -> io::Result<u64> {
    let mut total = 0;
    for entry in walkdir::WalkDir::new(path) {
        let entry = entry.map_err(io::Error::other)?;
        if entry.file_type().is_file() {
            total += fs::metadata(entry.path())?.len();
        }
    }
    Ok(total)
}
pub fn file_extension(path: &str) -> Option<String> {
    std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(String::from)
}
pub fn file_name(path: &str) -> Option<String> {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(String::from)
}
pub fn parent_directory(path: &str) -> Option<std::path::PathBuf> {
    std::path::Path::new(path).parent().map(|p| p.to_path_buf())
}
pub fn absolute_path(path: &str) -> io::Result<std::path::PathBuf> {
    fs::canonicalize(path)
}
