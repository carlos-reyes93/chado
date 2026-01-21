use tabled::{
    Table,
    settings::{Rotate, Style},
};

pub trait BasicArgs {
    fn get_org(&self) -> &Option<String>;
    fn get_project(&self) -> &Option<String>;
    fn parse_org(&self) -> String {
        match &self.get_org() {
            Some(res) => res.clone(),
            None => match std::env::var("CHADO_ORG") {
                Ok(res) => res,
                Err(_) => panic!("CHADO_ORG must be defined"),
            },
        }
    }
    fn parse_project(&self) -> String {
        match &self.get_project() {
            Some(res) => res.clone(),
            None => std::env::var("CHADO_PROJECT").expect("CHADO_PROJECT must be defined"),
        }
    }
}

pub fn print_vert_table(mut table: Table) {
    table.with(Style::modern_rounded());
    table.with(Rotate::Left);
    println!("{}", table);
}

pub fn print_table(mut table: Table) {
    let count_elements = table.count_rows();
    table.with(Style::modern_rounded());
    println!("{}", table);
    println!("{} item(s) found!", count_elements);
}
