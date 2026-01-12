use tabled::{
    Table,
    settings::{Panel, Rotate, Style},
};

pub fn print_vert_table(mut table: Table) {
    table.with(Style::modern_rounded());
    table.with(Rotate::Left);
    println!("{}", table);
}

pub fn print_table(mut table: Table, identifier: Option<String>) {
    let count_elements = table.count_rows();
    table.with(Style::modern_rounded());
    table.with(Panel::footer(format!("{} {} found", count_elements, identifier.unwrap_or(String::from("item(s)")))));
    println!("{}", table);
}

pub fn parse_org(org: &Option<String>) -> String {
    match org {
        Some(org) => org.clone(),
        None => std::env::var("CHADO_ORG").expect("CHADO_ORG must be defined"),
    }
}
pub fn parse_project(project: &Option<String>) -> String {
    match project {
        Some(org) => org.clone(),
        None => std::env::var("CHADO_PROJECT").expect("CHADO_PROJECT must be defined"),
    }
}
