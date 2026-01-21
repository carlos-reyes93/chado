use crate::utils::BasicArgs;
use crate::utils;
use anyhow::Error;
use azure_devops_rust_api::{Credential, git};
use clap::{Args, Subcommand};
use tabled::builder::Builder;

#[derive(Subcommand)]
pub enum ReposSubcommands {
    List(ListArgs),
    View(ViewArgs),
}

#[derive(Args)]
pub struct ListArgs {
    org: Option<String>,
    project: Option<String>,
}

impl BasicArgs for ListArgs {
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

impl BasicArgs for ViewArgs {
    fn get_org(&self) -> &Option<String> {
        &self.org
    }

    fn get_project(&self) -> &Option<String> {
        &self.project
    }
}

async fn list_repo(credentials: Credential, args: ListArgs) -> Result<(), Error> {
    let git_client = git::ClientBuilder::new(credentials).build();
    let repos = git_client
        .repositories_client()
        .list(args.parse_project(), args.parse_org())
        .await?
        .value;
    let mut builder = Builder::default();
    builder.push_record(["Id", "Name", "URL"]);
    for repo in repos.iter() {
        builder.push_record([
            &repo.id,
            &repo.name,
            &repo.remote_url.clone().unwrap_or_default(),
        ]);
    }

    let table = builder.build();
    utils::print_table(table);

    Ok(())
}
async fn view_repo(credentials: Credential, args: ViewArgs) -> Result<(), Error> {
    let git_client = git::ClientBuilder::new(credentials).build();
    let fetched_repo = git_client
        .repositories_client()
        .get_repository(args.parse_org(), &args.repo, args.parse_project())
        .await?;
    let headers = vec!["Name", "URL", "Branch"];
    let default_header = String::from("N/A");
    let web_url = fetched_repo.web_url.unwrap_or(default_header.clone());
    let default_branch = fetched_repo
        .default_branch
        .unwrap_or(default_header.clone());
    let data = vec![fetched_repo.name, web_url, default_branch];
    let mut builder = Builder::default();
    builder.push_record(headers);
    builder.push_record(data);
    let table = builder.build();

    utils::print_vert_table(table);

    Ok(())
}

pub async fn match_repos(command: ReposSubcommands, credentials: Credential) -> Result<(), Error> {
    match command {
        ReposSubcommands::List(args) => list_repo(credentials, args).await?,
        ReposSubcommands::View(args) => view_repo(credentials, args).await?,
    };
    Ok(())
}
