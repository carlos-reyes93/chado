use anyhow::Error;
use azure_devops_rust_api::{Credential, wit::{self, models::WorkItemReference, work_items}};
use clap::{Args, Subcommand};
use tabled::{
    builder::Builder,
};
use crate::utils::{self, print_table};

#[derive(Subcommand)]
pub enum BoardSubcommands {
    List(ListArgs),
    View(ViewArgs),
}

pub enum WorkItemType {
    Bug,
    Task,
    PBI,
    Epic,
}

#[derive(Args)]
pub struct ListArgs {
    org: Option<String>,
    project: Option<String>,
    #[arg(short='s', long)]
    state_filter: Option<String>,
    #[arg(short='f', long)]
    wit_filter: Option<String>,
    #[arg(short,long, default_value_t = 20)]
    limit: u8,
}

#[derive(Args)]
pub struct ViewArgs {
    org: Option<String>,
    project: Option<String>,
}

fn build_wiql_query(
    project: String,
    state_filter: Option<String>,
    work_item_type_filter: Option<String>,
) -> String {
    let mut wiql_query = format!(
        "SELECT [System.Id], [System.Title], [System.State], [System.WorkItemType], [System.AssignedTo], [System.CreatedDate], [Microsoft.VSTS.Common.Priority] FROM WorkItems WHERE [System.TeamProject] = '{project}' AND [System.AssignedTo] = @Me"
    );

    // Add state filter if provided
    if let Some(state) = state_filter {
        println!("State Filter: {}", state);
        wiql_query.push_str(&format!(" AND [System.State] = '{state}'"));
    }

    // Add work item type filter if provided
    if let Some(wit_type) = work_item_type_filter {
        println!("WIT Type Filter: {}", wit_type);
        wiql_query.push_str(&format!(" AND [System.WorkItemType] = '{wit_type}'"));
    }

    wiql_query.push_str(" ORDER BY [System.CreatedDate] DESC");
    wiql_query
}

async fn list_board(credentials: Credential, args: &ListArgs) -> Result<(), Error> {
    let board_client = wit::ClientBuilder::new(credentials).build();
    let org = utils::parse_org(&args.org);
    let project = utils::parse_project(&args.project);
    let body = build_wiql_query(project.clone(),args.state_filter.clone(),args.wit_filter.clone());
    let query = wit::models::Wiql {
        query: Some(body),
    };
    let items = board_client.
        wiql_client().query_by_wiql(&org, query, String::new(), &project).await?;
    let work_items = items.work_items;
    let limit = args.limit;
    if work_items.is_empty() {
        println!("Empty");
        return Ok(());
    }
    let work_items: Vec<&WorkItemReference> = work_items.iter().take(limit.into()).collect();
    let mut builder = Builder::default();
    builder.push_record(["Id", "Name", "Type", "Status"]);

    for work_item in work_items.iter() {
        let info = board_client.work_items_client().get_work_item(&org,work_item.id.unwrap(),&project).await?;
        let id = info.id;
        let it = info.fields.as_object().expect("Can be converted to an object");
        let title = it.get("System.Title").and_then(|t| t.as_str()).unwrap_or("No Title");
        let wit_type = it.get("System.WorkItemType").and_then(|t| t.as_str()).unwrap_or("No Type");
        let status = it.get("System.State").and_then(|t| t.as_str()).unwrap_or("No Status");
            
        builder.push_record([id.to_string(),title.to_string(), wit_type.to_string(), status.to_string()]);
    }
    let table = builder.build();

    print_table(table);

    Ok(())
}

async fn view_board(credentials: Credential, args: &ViewArgs) ->Result<(), Error>{
    Ok(())
}
// async fn view_repo(credentials: Credential, args: &ViewArgs) -> Result<(), Error> {
//     let git_client = git::ClientBuilder::new(credentials).build();
//     let org = utils::parse_org(&args.org);
//     let project = utils::parse_project(&args.project);
//     let fetched_repo = git_client
//         .repositories_client()
//         .get_repository(org, &args.repo, project)
//         .await?;
//     let headers = vec!["Name", "URL", "Branch"];
//     let default_header = String::from("N/A");
//     let web_url = fetched_repo.web_url.unwrap_or(default_header.clone());
//     let default_branch = fetched_repo
//         .default_branch
//         .unwrap_or(default_header.clone());
//     let data = vec![fetched_repo.name, web_url, default_branch];
//     let mut builder = Builder::default();
//     builder.push_record(headers);
//     builder.push_record(data);
//     let table = builder.build();
//
//     utils::print_vert_table(table);
//
//
//     Ok(())
// }


pub async fn match_boards(command: &BoardSubcommands, credentials: Credential) -> Result<(), Error> {
    match &command {
        BoardSubcommands::List(args) => list_board(credentials, args).await?,
        BoardSubcommands::View(args) => view_board(credentials, args).await?,
    };
    Ok(())
}

