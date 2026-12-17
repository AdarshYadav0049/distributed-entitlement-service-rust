use anyhow::Context;
use sqlx::PgPool;

use crate::application::user_repository::{DuplicateEmail, UserRepository};
use crate::domain::entities::entitlements::Role;
use crate::domain::entities::user::{User, UserId};

#[derive(Clone)]
pub(crate) struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl UserRepository for PostgresUserRepository {
    async fn email_exists(&self, email: &str) -> anyhow::Result<bool> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM users WHERE email = lower(trim($1)))",
        )
        .bind(email)
        .fetch_one(&self.pool)
        .await
        .context("looking up user by email")
    }
  
    async fn save(&self, user: &User) -> anyhow::Result<()> {
        let role = match user.role() {
            Role::Admin => "admin",
            Role::User => "user",
        };

        let result = sqlx::query(
            "INSERT INTO users (id, company_id, manager_id, name, email, role)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (email) DO NOTHING",
        )
        .bind(user.id().into_uuid())
        .bind(user.company_id().into_uuid())
        .bind(user.manager_id().map(UserId::into_uuid))
        .bind(user.name())
        .bind(user.email())
        .bind(role)
        .execute(&self.pool)
        .await
        .context("Failed to insert user in database")?;

        if result.rows_affected() == 0 {
            return Err(DuplicateEmail.into());
        }
        Ok(())
    }
    async fn find(&self, id: UserId) -> anyhow::Result<Option<User>> {
        sqlx::query_as::<_, User>(
            "SELECT id, company_id, manager_id, name, email, role FROM users WHERE id = $1",
        )
            .bind(id.into_uuid())
            .fetch_optional(&self.pool)
            .await
            .context("looking up user by ID")
    }

    async fn find_by_email(&self, email: &str) -> anyhow::Result<Option<User>> {
        anyhow::ensure!(!email.trim().is_empty(), "Email is required");
        let valid = email.split_once('@').is_some_and(|(local, domain)|{
            !local.is_empty() && !domain.contains('@')
                &&  domain.split_once('.').is_some_and(|(left, right)| {
                !left.is_empty() && !right.is_empty()
            })
        });
        anyhow::ensure!(valid&& !email.chars().any(char::is_whitespace), "Invalid email address");
        sqlx::query_as::<_, User>(
            "SELECT id, company_id, manager_id, name, email, role FROM users WHERE email = lower($1)",
        )
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .context("looking up user by email")
        
    }
}
