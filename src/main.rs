use clap::Parser;
use clap::Subcommand;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add,
    List,
    Delete,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Add => println!("Tryna add"),
        Command::List => println!("Tryna list"),
        Command::Delete => println!("Tryna delete"),
    }
}
