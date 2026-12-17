use std::fmt;

use anyhow::{Context, Result};
use crate::application::company_repository::CompanyRepository;
use super::user_repository::{DuplicateEmail, UserRepository};
use crate::domain::entities::company::CompanyId;
use crate::domain::entities::user::User;

#[derive(Debug)]
pub(crate) struct InvalidUser;

impl fmt::Display for InvalidUser {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid user")
    }
}

pub(crate) async fn create_user(
    user_repo: &impl UserRepository,
    comp_repo: &impl CompanyRepository,
    company_name: &str,
    name: &str,
    email: String,
    manager_email: Option<String>,
) -> Result<User> {
    let company = comp_repo
        .find_by_name(company_name)
        .await?
        .context("Company not found")
        .context(InvalidUser)?;
    let company_id = company.id();
    let manager_id = match manager_email.as_deref() {
        None => None,
        Some(manager_email) => {
            let manager = user_repo
                .find_by_email(manager_email)
                .await?
                .context("Manager not found")
                .context(InvalidUser)?;

            if manager.company_id() != company_id {
                return Err(anyhow::anyhow!("Manager belongs to a different company")
                    .context(InvalidUser));
            }

            Some(manager.id())
        }
    };
    let user = User::new(company_id, name, email, manager_id).context(InvalidUser)?;
    if user_repo.email_exists(user.email()).await? {
        return Err(DuplicateEmail.into());
    }
    
    user_repo.save(&user).await?;
    Ok(user)
}

async fn create_admin(
    user_repo: &impl UserRepository,
    comp_repo: &impl CompanyRepository,
    company_id: CompanyId,
    name: &str,
    email: String,
)-> Result<User> {
    let admin = User::new_admin(company_id, name, email)?;
    comp_repo.find(company_id).await?.context("Company not found")?;
    user_repo.save(&admin).await?;
    Ok(admin)
}
