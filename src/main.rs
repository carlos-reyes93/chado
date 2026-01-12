use anyhow::{Error, Result};
use clap::{Parser, Subcommand};

mod auth;
mod repos;
mod utils;
mod boards;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(subcommand)]
    Repo(repos::ReposSubcommands),
    #[command(subcommand)]
    Board(boards::ReposSubcommands),
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    let credentials = crate::auth::get_credential()?;

    match &cli.command {
        Commands::Repo(command) => repos::match_repos(command, credentials).await?,
        Commands::Board(command) => boards::match_boards(command, credentials).await?,
    }
    Ok(())
}
