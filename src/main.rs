use clap::Parser;
use clap::Subcommand;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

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
            add(tag, &path)
        }
        Command::List => println!("Tryna list"),
        Command::Delete { tag } => println!("Tryna delete {tag}"),
    }
}

fn add(tag: String, path: &str) {
    let full_path = construct_path(path);
    let mut bm = load_bookmarks();

    if bm.contains_key(&tag) {
        println!("Tag {tag} already exists!");
    }

    bm.insert(tag, full_path);

    let json = serde_json::to_string_pretty(&bm).expect("Failed to serialize bookmarks");
    fs::write(bookmarks_path(), json).expect("Failed to write to bookmarks file");
}

fn construct_path(path: &str) -> String {
    let path = Path::new(&path);

    if !path.exists() {
        panic!("Path does not exist!");
    } else if !path.is_dir() {
        panic!("Path is not a directory!");
    }

    let full_path = fs::canonicalize(&path).expect("Failed to canonicalize path");

    full_path.to_string_lossy().to_string() // TODO: return pathBuf instead?
}

fn load_bookmarks() -> HashMap<String, String> {
    // TODO: detecting if dir deleted unexpectedly?
    match fs::read_to_string(bookmarks_path()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn bookmarks_path() -> PathBuf {
    let home = std::env::var("HOME").expect("HOME not set");
    Path::new(&home).join(".bookmarks")
}
