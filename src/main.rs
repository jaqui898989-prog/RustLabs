use clap::Parser;
use std::fs;
#[derive(Parser)]
struct Cli {
    #[arg(long)]
    status: bool,
    #[arg(long)]
    list: Option<String>,
}
fn main() {
    let cli = Cli::parse();
    if let Some(path) = cli.list {
        match fs::read_dir(path) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    println!("{}", entry.path().display());
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
    } else if cli.status {
        println!("RustLabs is running");
    } else {
        println!("Welcome to RustLabs");
    }
}
pub mod file_info;
