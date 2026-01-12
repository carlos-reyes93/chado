use anyhow::Result;
use azure_devops_rust_api::Credential;

pub fn get_credential() -> Result<Credential> {
    let token = std::env::var("CHADO_TOKEN").expect("CHADO_TOKEN must be set");

    Ok(Credential::from_pat(token))
}
