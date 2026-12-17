use core::fmt;
use crate::application::company_repository::CompanyRepository;
use crate::application::entitlement_repository::EntitlementRepository;
use crate::domain::entities::company::CompanyId;
use crate::domain::entities::entitlements::{Entitlement, Tier};
use anyhow::{Result,Context};
#[derive(Debug)]
pub(crate) struct InvalidEntitlement;

impl fmt::Display for InvalidEntitlement{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Invalid entitlement")
    }
}

pub(crate) async fn create_entitlment(
    entity_repo: &impl EntitlementRepository,
    company_repo: &impl CompanyRepository,
    company_name: String,
    name: &str,
    tiers: Vec<Tier>,
) -> Result<Entitlement> {
    let company = company_repo.find_by_name(company_name)
        .await
        .context("error which fetching company")?
        .context(InvalidEntitlement)?;
    let entitlement = Entitlement::new(name.to_string(),company.id(),tiers).context(InvalidEntitlement).context("error creating entitlement")?;
    entity_repo.add_to_company()

    
}