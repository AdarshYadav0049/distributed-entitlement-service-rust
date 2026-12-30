use super::*;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

struct Fixture {
    repo: PostgresEntitlementRepository,
    entitlement: Entitlement,
    recipient: UserId,
    admin: UserId,
    basic: TierId,
    pro: TierId,
}

impl Fixture {
    async fn new() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        // Temporary tables belong to one session. An accidental pool checkout
        // inside the transaction will time out instead of using another session.
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(5))
            .after_connect(|conn, _| {
                Box::pin(async move {
                    sqlx::query("SET search_path = pg_temp")
                        .execute(conn)
                        .await?;
                    Ok(())
                })
            })
            .connect(&std::env::var("DATABASE_URL")?)
            .await?;

        for migration in [
            include_str!("../../../migrations/20261210110000_create_companies.sql"),
            include_str!("../../../migrations/20261210120000_create_users.sql"),
            include_str!("../../../migrations/20261214192322_create_entitlement.sql"),
            include_str!("../../../migrations/20261214192449_create_tiers.sql"),
            include_str!("../../../migrations/20261214192500_create_entitlement_grants.sql"),
        ] {
            let sql = migration.replace("CREATE TABLE", "CREATE TEMP TABLE");
            sqlx::raw_sql(&sql).execute(&pool).await?;
        }

        let company = Uuid::new_v4();
        let admin = UserId::new(Uuid::new_v4());
        let recipient = UserId::new(Uuid::new_v4());
        let id = EntitlementId::new(Uuid::new_v4());
        let basic = TierId::new(Uuid::new_v4());
        let pro = TierId::new(Uuid::new_v4());
        sqlx::query("INSERT INTO companies (id, name) VALUES ($1, 'Acme')")
            .bind(company)
            .execute(&pool)
            .await?;
        sqlx::query(
            "INSERT INTO users (id, company_id, name, email, role) VALUES
             ($1, $3, 'Admin', 'admin@example.com', 'admin'),
             ($2, $3, 'Alice', 'alice@example.com', 'user')",
        )
        .bind(admin)
        .bind(recipient)
        .bind(company)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO entitlements (id, company_id, name, created_by)
             VALUES ($1, $2, 'storage', $3)",
        )
        .bind(id)
        .bind(company)
        .bind(admin)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO tiers (id, company_id, entitlement_id, name, created_by) VALUES
             ($1, $3, $4, 'basic', $5), ($2, $3, $4, 'pro', $5)",
        )
        .bind(basic)
        .bind(pro)
        .bind(company)
        .bind(id)
        .bind(admin)
        .execute(&pool)
        .await?;

        let repo = PostgresEntitlementRepository::new(pool);
        let entitlement = repo.find(id).await?.context("Missing test entitlement")?;
        repo.grant_access(&entitlement, basic, recipient, admin)
            .await?;
        Ok(Self {
            repo,
            entitlement,
            recipient,
            admin,
            basic,
            pro,
        })
    }

    async fn change(&self, from: TierId, to: TierId) -> anyhow::Result<()> {
        self.repo
            .change_access_tier(&self.entitlement, self.recipient, from, to, self.admin)
            .await
    }

    async fn grants(&self) -> anyhow::Result<Vec<(Uuid, TierId, UserId)>> {
        Ok(sqlx::query_as(
            "SELECT id, tier_id, granted_by FROM entitlement_grants
             WHERE user_id = $1 AND entitlement_id = $2",
        )
        .bind(self.recipient)
        .bind(self.entitlement.id())
        .fetch_all(&self.repo.pool)
        .await?)
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL via DATABASE_URL"]
async fn change_access_tier_commits_one_grant() -> anyhow::Result<()> {
    let f = Fixture::new().await?;
    f.change(f.basic, f.pro).await?;
    let grants = f.grants().await?;
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].1, f.pro);
    assert_eq!(grants[0].2, f.admin);
    Ok(())
}

#[tokio::test]
#[ignore = "requires PostgreSQL via DATABASE_URL"]
async fn change_access_tier_rejects_stale_request() -> anyhow::Result<()> {
    let f = Fixture::new().await?;
    f.change(f.basic, f.pro).await?;
    let before = f.grants().await?;
    assert!(f.change(f.basic, f.pro).await.is_err());
    assert_eq!(f.grants().await?, before);
    Ok(())
}

#[tokio::test]
#[ignore = "requires PostgreSQL via DATABASE_URL"]
async fn change_access_tier_rolls_back_failed_insert() -> anyhow::Result<()> {
    let f = Fixture::new().await?;
    let before = f.grants().await?;
    let missing_tier = TierId::new(Uuid::new_v4());
    let error = f.change(f.basic, missing_tier).await.unwrap_err();
    let db_error = error
        .downcast_ref::<sqlx::Error>()
        .and_then(sqlx::Error::as_database_error)
        .context("Expected a PostgreSQL error")?;
    assert!(db_error.is_foreign_key_violation());
    assert_eq!(f.grants().await?, before);
    Ok(())
}
