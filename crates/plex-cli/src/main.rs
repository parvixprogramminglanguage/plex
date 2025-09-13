use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "plex")]
#[command(about = "The Plex Programming Language CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run { file: String },
    Check { file: String },
    Repl,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Run { file } => println!("Running {file}"),
        Commands::Check { file } => println!("Checking {file}"),
        Commands::Repl => println!("Starting REPL..."),
    }
    Ok(())
}
