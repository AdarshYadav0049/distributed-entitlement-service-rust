use crate::domain::entities::entitlements:: Role;
use crate::domain::entities::company::CompanyId;
use anyhow::Result;
use sqlx::encode::IsNull::No;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserId(pub(crate) Uuid);
impl UserId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}
#[derive(sqlx::FromRow,Debug, PartialEq, Eq)]
pub struct User {
    id: UserId,
    company_id: CompanyId,
    manager_id: Option<UserId>,
    role: Role,
    name: String,
    email: String,
}

impl User {
    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn company_id(&self) -> CompanyId {
        self.company_id
    }

    pub fn manager_id(&self) -> Option<UserId> {
        self.manager_id
    }

    pub fn role(&self) -> &Role {
        &self.role
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn new(
        company_id: CompanyId,
        name: &str,
        email: String,
        manager_id: Option<UserId>,
    ) -> Result<Self> {
        let name = name.trim();
        anyhow::ensure!(!name.is_empty(), "Name is required");
        anyhow::ensure!(!email.trim().is_empty(), "Email is required");
        let valid = email.split_once('@').is_some_and(|(local, domain)|{
            !local.is_empty() && !domain.contains('@')
            &&  domain.split_once('.').is_some_and(|(left, right)| {
                !left.is_empty() && !right.is_empty()
            })
        });
        anyhow::ensure!(valid&& !email.chars().any(char::is_whitespace), "Invalid email address");
        Ok(Self {
            id: UserId::new(Uuid::new_v4()),
            company_id,
            manager_id,
            role: Role::User,
            name: name.to_owned(),
            email: email.to_lowercase(),
        })
    }

    pub fn new_admin(
        company_id: CompanyId,
        name: &str,
        email: String,
    ) -> Result<Self> {
        Ok(Self {
            role: Role::Admin,
            ..Self::new(company_id, name, email, None)?
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_with_email(email: &str) -> Result<User> {
        User::new(CompanyId::new(Uuid::nil()), "Alice", email.to_owned(), None)
    }

    #[test]
    fn normalizes_email_for_users_and_admins() {
        let email = "Alice@Example.COM";
        let user = user_with_email(email).expect("email should be valid");
        let admin = User::new_admin(user.company_id(), "Alice", email.to_owned()).unwrap();
        assert_eq!(user.email(), "alice@example.com");
        assert_eq!(admin.email(), "alice@example.com");
    }

    #[test]
    fn rejects_blank_email() {
        for email in ["", "   "] {
            let err = user_with_email(email).expect_err("blank email should fail");
            assert_eq!(err.to_string(), "Email is required");
        }
    }

    #[test]
    fn rejects_malformed_email() {
        for email in ["alice", "@example.com", "alice@example", "a@@example.com", "a b@example.com"] {
            let err = user_with_email(email).expect_err(email);
            assert_eq!(err.to_string(), "Invalid email address", "input: {email:?}");
        }
    }
} 
