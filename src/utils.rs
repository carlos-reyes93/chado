pub trait AzArgs {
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


pub fn print_pagination(offset: &usize, limit: &usize, count: &i32) {
    println!("Showing {} to {} of {}", offset + 1, limit * (offset/limit + 1), count);
}

