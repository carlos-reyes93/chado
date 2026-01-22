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
    Repos(repos::ReposSubcommands),
    #[command(subcommand)]
    Boards(boards::BoardsSubcommands),
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    let credentials = crate::auth::get_credential()?;

    match &cli.command {
        Commands::Repos(cmds) => repos::az_match(cmds, credentials).await?,
        Commands::Boards(cmds) => boards::az_match(cmds, credentials).await?,
    }
    Ok(())
}
