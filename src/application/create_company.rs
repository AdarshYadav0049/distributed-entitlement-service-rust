use std::fmt;
use std::fmt::Formatter;
use crate::application::company_repository::CompanyRepository;
use crate::application::user_repository::UserRepository;
use anyhow::Result;
use crate::domain::entities::company::Company;
use crate::domain::entities::user::User;

#[derive(Debug)]
pub struct InvalidCompanyError;

impl fmt::Display for InvalidCompanyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid company")
    }
}

pub(crate) async fn create_company(
    user_repo: &impl UserRepository,
    comp_repo: &impl CompanyRepository,
    name: &str,
    admin_name: &str,
    admin_email: &str,
) -> Result<Company> {
    let company = Company::new(name.parse()?)?;
    let user = User::new_admin(company.id(), admin_name, admin_email.parse()?)?;
    comp_repo.save_with_admin(&company, &user).await?;
    Ok(company)
}
