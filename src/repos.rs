use crate::utils::AzArgs;
use crate::utils;
use anyhow::Error;
use azure_devops_rust_api::{Credential, git};
use clap::{Args, Subcommand};
use tabled::builder;
use std::process;

#[derive(Subcommand)]
pub enum ReposSubcommands {
    List(ListArgs),
    View(ViewArgs),
}

#[derive(Args)]
pub struct ListArgs {
    org: Option<String>,
    project: Option<String>,
    #[arg(short, long)]
    offset: Option<usize>,
    #[arg(short, long)]
    limit: Option<usize>
}

impl AzArgs for ListArgs {
    fn get_org(&self) -> &Option<String> {
        &self.org
    }
    fn get_project(&self) -> &Option<String> {
        &self.project
    }
}

#[derive(Args)]
pub struct ViewArgs {
    repo: String,
    org: Option<String>,
    project: Option<String>,
}

impl AzArgs for ViewArgs {
    fn get_org(&self) -> &Option<String> {
        &self.org
    }

    fn get_project(&self) -> &Option<String> {
        &self.project
    }
}


async fn list_repo(credentials: Credential, args: &ListArgs) -> Result<(), Error> {
    let offset = &args.offset.unwrap_or(0);
    let limit = &args.limit.unwrap_or(10);
    let git_client = git::ClientBuilder::new(credentials).build();
    let repo_future = git_client
        .repositories_client()
        .list(args.parse_project(), args.parse_org())
        .await;
    let repos = match repo_future {
        Ok(res) => res,
        Err(_) => {
            eprintln!("Error fetching repos");
            process::exit(1);
        }
    };
    let count = &repos.count.unwrap_or_default();
    let mut builder = builder::Builder::default();
    builder.push_record(["Id", "Name", "URL"]);
    for repo in repos.value.iter().skip(*offset).take(*limit) {
        builder.push_record([
            &repo.id,
            &repo.name,
            &repo.remote_url.clone().unwrap_or_default(),
        ]);
    }

    let table = builder.build();
    println!("{}", table);
    utils::print_pagination(offset, limit, count);

    Ok(())
}
async fn view_repo(credentials: Credential, args: &ViewArgs) -> Result<(), Error> {
    let git_client = git::ClientBuilder::new(credentials).build();
    let fetched_repo = git_client
        .repositories_client()
        .get_repository(args.parse_org(), &args.repo, args.parse_project())
        .await?;
    let default_header = String::from("N/A");
    let web_url = fetched_repo.web_url.unwrap_or(default_header.clone());
    let default_branch = fetched_repo
        .default_branch
        .unwrap_or(default_header.clone());
    println!("Name: {}", fetched_repo.name);
    println!("URL: {}", web_url);
    println!("Branch: {}", default_branch);

    Ok(())
}

pub async fn az_match(command: &ReposSubcommands, credentials: Credential) -> Result<(), Error> {
    match command {
        ReposSubcommands::List(args) => list_repo(credentials, args).await?,
        ReposSubcommands::View(args) => view_repo(credentials, args).await?,
    };
    Ok(())
}
