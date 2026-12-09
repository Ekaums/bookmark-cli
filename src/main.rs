use clap::Parser;
use clap::Subcommand;
use std::fs;
use std::path::Path;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a bookmark
    Add { tag: String, path: String },
    /// List bookmarks
    List,
    /// Delete a bookmark
    Delete { tag: String },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Add { tag, path } => {
            println!("Tryna add {tag} for {path}");
            add(&tag, &path)
        }
        Command::List => println!("Tryna list"),
        Command::Delete { tag } => println!("Tryna delete {tag}"),
    }
}

fn add(tag: &str, path: &str) {
    let path = Path::new(&path);

    if !path.exists() {
        panic!("Path does not exist!");
    } else if !path.is_dir() {
        panic!("Path is not a directory!");
    }

    let full_path = fs::canonicalize(&path).expect("Failed to canonicalize path");
    println!("Full path: {}", full_path.display());
}
