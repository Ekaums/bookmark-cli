use clap::Parser;
use clap::Subcommand;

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
        Command::Add { path, tag } => println!("Tryna add {tag} for {path}"),
        Command::List => println!("Tryna list"),
        Command::Delete { tag } => println!("Tryna delete {tag}"),
    }
}
