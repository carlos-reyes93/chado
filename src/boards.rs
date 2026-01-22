use std::str::FromStr;

use anyhow::{Error, anyhow, Context, Result};
use azure_devops_rust_api::{
    Credential,
    wit::{self, models::WorkItemReference},
};
use clap::{Args, Subcommand};
use tabled::builder::Builder;

use crate::utils;
use crate::utils::AzArgs;

#[derive(Subcommand)]
pub enum BoardsSubcommands {
    List(ListArgs),
    View(ViewArgs),
}

enum WorkItemType {
    Bug(String),
    Task(String),
    ProductBacklogItem(String),
    Epic(String),
}

impl FromStr for WorkItemType {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bug" => Ok(WorkItemType::Bug("Bug".to_owned())),
            "task" => Ok(WorkItemType::Task("Task".to_owned())),
            "pbi" => Ok(WorkItemType::ProductBacklogItem(
                "Product Backlog Item".to_owned(),
            )),
            "epic" => Ok(WorkItemType::Epic("Epic".to_owned())),
            _ => Err(anyhow::Error::msg("invalid type; use bug|task|pbi|epic")),
        }
    }
}

enum WorkItemStatus {
    New(String),
    Approved(String),
    Committed(String),
    Done(String),
}

impl FromStr for WorkItemStatus {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "new" => Ok(WorkItemStatus::New("New".to_owned())),
            "approved" => Ok(WorkItemStatus::Approved("Approved".to_owned())),
            "committed" => Ok(WorkItemStatus::Committed("Committed".to_owned())),
            "done" => Ok(WorkItemStatus::Done("Done".to_owned())),
            _ => Err(anyhow::Error::msg(
                "invalid status; use new|approved|committed|done",
            )),
        }
    }
}

#[derive(Args)]
pub struct ListArgs {
    org: Option<String>,
    project: Option<String>,
    #[arg(short, long, default_value_t = 0)]
    offset: usize,
    #[arg(short, long, default_value_t = 10)]
    limit: usize,
    #[arg(short = 's', long)]
    state_filter: Option<String>,
    #[arg(short = 'f', long)]
    wit_filter: Option<String>,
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
    id: String,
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

fn build_wiql_query(
    project: String,
    state_filter: Option<String>,
    work_item_type_filter: Option<String>,
) -> Result<String, Error> {
    let mut wiql_query = format!(
        "SELECT [System.Id], [System.Title], [System.State], [System.WorkItemType], [System.AssignedTo], [System.CreatedDate], [Microsoft.VSTS.Common.Priority] FROM WorkItems WHERE [System.TeamProject] = '{project}' AND [System.AssignedTo] = @Me"
    );

    if let Some(state) = state_filter {
        let status: WorkItemStatus = state
            .to_ascii_lowercase()
            .parse()
            .map_err(|_| anyhow!("Invalid status"))?;
        let status = match status {
            WorkItemStatus::New(s) => s,
            WorkItemStatus::Approved(s) => s,
            WorkItemStatus::Committed(s) => s,
            WorkItemStatus::Done(s) => s,
        };
        wiql_query.push_str(&format!(" AND [System.State] = '{status}'"));
    }

    if let Some(wit_type) = work_item_type_filter {
        let filter: WorkItemType = wit_type.to_ascii_lowercase().parse().unwrap();
        let filter = match filter {
            WorkItemType::Bug(proper_str) => proper_str,
            WorkItemType::Task(proper_str) => proper_str,
            WorkItemType::ProductBacklogItem(proper_str) => proper_str,
            WorkItemType::Epic(proper_str) => proper_str,
        };
        wiql_query.push_str(&format!(" AND [System.WorkItemType] = '{filter}'"));
    }

    wiql_query.push_str(" ORDER BY [System.CreatedDate] DESC");
    Ok(wiql_query)
}

async fn list_board(credentials: Credential, args: &ListArgs) -> Result<(), Error> {
    let board_client = wit::ClientBuilder::new(credentials).build();
    let org = args.parse_org();
    let project = args.parse_project();
    let body = build_wiql_query(
        project.clone(),
        args.state_filter.clone(),
        args.wit_filter.clone(),
    )?;
    let query = wit::models::Wiql { query: Some(body) };
    let items = board_client
        .wiql_client()
        .query_by_wiql(&org, query, String::new(), &project)
        .await?;
    let work_items = &items.work_items;
    if work_items.is_empty() {
        println!("Empty");
        return Ok(());
    }
    let work_items: Vec<&WorkItemReference> = work_items
        .iter()
        .skip(args.offset)
        .take(args.limit)
        .collect();
    let mut builder = Builder::default();
    builder.push_record(["Id", "Name", "Type", "Status"]);

    for work_item in work_items.iter() {
        let info = board_client
            .work_items_client()
            .get_work_item(&org, work_item.id.unwrap(), &project)
            .await?;
        let id = info.id;
        let it = info
            .fields
            .as_object()
            .expect("Can be converted to an object");
        let title = it
            .get("System.Title")
            .and_then(|t| t.as_str())
            .unwrap_or("No Title");
        let wit_type = it
            .get("System.WorkItemType")
            .and_then(|t| t.as_str())
            .unwrap_or("No Type");
        let status = it
            .get("System.State")
            .and_then(|t| t.as_str())
            .unwrap_or("No Status");

        builder.push_record([
            id.to_string(),
            title.to_string(),
            wit_type.to_string(),
            status.to_string(),
        ]);
    }
    let table = builder.build();
    println!("{}", table);
    let count: i32 = items.work_items.len() as i32;
    utils::print_pagination(&args.offset, &args.limit, &count);

    Ok(())
}

fn format_html(input: &str) -> String {
    input.replace("<div>","").replace("<span>", "").replace("</div>", "").replace("&nbsp;", "\n").replace("<br>", "\n").replace("</span>", "").replace("&amp;", "&")
}

fn print_separator() {
    println!("{}",str::repeat("=", 80))
}
const CHILD_RELATION_TYPE: &str = "System.LinkTypes.Hierarchy-Forward";
const PARENT_RELATION_TYPE: &str = "System.LinkTypes.Hierarchy-Reverse";
const RELATED_RELATION_TYPE: &str = "System.LinkTypes.Related";

fn work_item_id_from_url(url: &str) -> Result<i32> {
    url.rsplit('/')
        .next()
        .ok_or_else(|| anyhow!("Failed to extract last segment of URL: {url}"))?
        .parse::<i32>()
        .with_context(|| format!("Failed to parse work item id from url: {url}"))
}

async fn view_board(credentials: Credential, args: &ViewArgs) -> Result<(), Error> {
    let board_client = wit::ClientBuilder::new(credentials).build();
    let org = args.parse_org();
    let project = args.parse_org();
    let wit_id: i32 = args.id.parse().unwrap();
    let item = board_client
        .work_items_client()
        .get_work_item(&org, wit_id, &project)
        .await?;
    let relations: Vec<i32> = item.relations.iter().filter(|relation| relation.link.rel == CHILD_RELATION_TYPE).filter_map(|relation| work_item_id_from_url(&relation.link.url).ok()).collect();
    println!("{:#?}", relations);
    if let Some(fields) = item.fields.as_object() {
        println!("Work Item: {:>8}", format!("{}", item.id));
        if let Some(name) = fields.get("System.Title").and_then(|t| t.as_str()) {
            println!("Name: {:>8}", format!("{}", name));
        }

        if let Some(status) = fields.get("System.State").and_then(|t| t.as_str()) {
            println!("Status: {:>8}", format!("{}", status))
        }

        if let Some(wit_type) = fields.get("System.WorkItemType").and_then(|t| t.as_str()) {
            println!("Type: {:>8}", format!("{}", wit_type))
        }

        if let Some(created_date) = fields.get("System.CreatedDate").and_then(|t| t.as_str()) {
            println!("Created at: {:>8}", format!("{}", created_date))
        }

        if let Some(priority) = fields.get("Microsoft.VSTS.Common.Priority") {
            println!("Priority: {:>8}", format!("{}", priority))
        }

        if let Some(createdby) = fields.get("System.CreatedBy").and_then(|t| t.as_object())
            && let Some(display_name) = createdby.get("displayName").and_then(|t| t.as_str())
        {
            println!("Created by: {}", display_name)
        }
        if let Some(changeby) = fields.get("System.ChangedBy").and_then(|t| t.as_object())
            && let Some(display_name) = changeby.get("displayName").and_then(|t| t.as_str())
        {
            println!("Changed by: {}", display_name)
        }

        if let Some(desc) = fields.get("System.Description").and_then(|t| t.as_str()) {
            println!("Description: \n{:>8}", format!("{}", format_html(&desc)));
            print_separator()
        }

        if let Some(ac) = fields.get("Microsoft.VSTS.Common.AcceptanceCriteria").and_then(|t| t.as_str()) {
            println!("Acceptance Criteria: \n{:>16}", format!("{}", format_html(&ac)));
            print_separator()
        }
    }

    Ok(())
}

pub async fn az_match(command: &BoardsSubcommands, credentials: Credential) -> Result<(), Error> {
    match &command {
        BoardsSubcommands::List(args) => list_board(credentials, args).await?,
        BoardsSubcommands::View(args) => view_board(credentials, args).await?,
    };
    Ok(())
}
