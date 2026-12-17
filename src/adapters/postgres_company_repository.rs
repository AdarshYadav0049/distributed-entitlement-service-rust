use sqlx::PgPool;
use anyhow::Context;
use crate::application::company_repository::CompanyRepository;
use crate::domain::entities::company::{Company, CompanyId};
use crate::domain::entities::user::User;
#[derive(Clone)]
pub(crate) struct PostgresCompanyRepository {
    pool: PgPool,
}

impl PostgresCompanyRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl CompanyRepository for crate::adapters::postgres_company_repository::PostgresCompanyRepository {
    async fn find(&self, id: CompanyId) -> anyhow::Result<Option<Company>> {
        sqlx::query_as::<_, Company>(
            "SELECT id, name FROM companies WHERE id = $1",
        )
            .bind(id.into_uuid())
            .fetch_optional(&self.pool)
            .await
            .context("Failed to find company")
    }

    async fn find_by_name(&self, name: &str) -> anyhow::Result<Option<Company>> {
        let mut companies = sqlx::query_as::<_, Company>(
            "SELECT id, name FROM companies WHERE lower(name) = lower($1) LIMIT 2",
        )
        .bind(name.trim())
        .fetch_all(&self.pool)
        .await
        .context("Failed to find company")?;

        anyhow::ensure!(companies.len() <= 1, "Company name is ambiguous");
        Ok(companies.pop())
    }

    async fn save_with_admin(&self, company: &Company, admin: &User) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query("INSERT INTO companies (id, name) VALUES ($1, $2)")
            .bind(company.id())
            .bind(company.name())
            .execute(&mut *tx)
            .await?;

        sqlx::query(
            "INSERT INTO users (id, company_id, name, email, role)
     VALUES ($1, $2, $3, $4, 'admin')",
        )
            .bind(admin.id())
            .bind(company.id())
            .bind(admin.name())
            .bind(admin.email())
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }
}
