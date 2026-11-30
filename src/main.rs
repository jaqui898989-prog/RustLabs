use clap::Parser;
use std::fs;
pub mod file_info;
#[derive(Parser)]
struct Cli {
    #[arg(long)]
    status: bool,
    #[arg(long)]
    list: Option<String>,
    #[arg(long)]
    size: Option<String>,
}
fn main() {
    let cli = Cli::parse();
    if let Some(path) = cli.size {
        match file_info::size(&path) {
            Ok(bytes) => println!("{} bytes", bytes),
            Err(e) => eprintln!("{}", e),
        }
    } else if let Some(path) = cli.list {
        match fs::read_dir(path) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    println!("{}", entry.path().display());
                }
            }
            Err(e) => eprintln!("{}", e),
        }
    } else if cli.status {
        println!("RustLabs is running");
    } else {
        println!("Welcome to RustLabs");
    }
}
pub mod file_ops;
