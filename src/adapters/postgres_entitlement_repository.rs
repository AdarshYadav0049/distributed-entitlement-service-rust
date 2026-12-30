use anyhow::Context;
use axum::Json;
use sqlx::PgPool;
use uuid::Uuid;
use crate::application::entitlement_repository::EntitlementRepository;
use crate::domain::entities::company::CompanyId;
use crate::domain::entities::entitlements::{Entitlement, EntitlementId, TierId};
use crate::domain::entities::user::{User, UserId};

#[cfg(test)]
mod tests;

#[derive(serde::Serialize)]
struct TierInsert<'a> {
    id: uuid::Uuid,
    name: &'a str,
}
#[derive(Clone)]
pub(crate) struct PostgresEntitlementRepository {
    pool: PgPool,
}

impl PostgresEntitlementRepository {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl EntitlementRepository for PostgresEntitlementRepository {
    async fn find(&self, id: EntitlementId) -> anyhow::Result<Option<Entitlement>> {
        sqlx::query_as::<_, Entitlement>(
            "SELECT e.id, e.name, e.company_id,
                    COALESCE((
                        SELECT jsonb_agg(jsonb_build_object(
                            'id', t.id,
                            'entitlement_id', t.entitlement_id,
                            'name', t.name
                        ) ORDER BY t.name)
                        FROM tiers t
                        WHERE t.entitlement_id = e.id AND t.company_id = e.company_id
                    ), '[]'::jsonb) AS tiers
             FROM entitlements e
             WHERE e.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .context("Entitlement query failed")
    }

    async fn add_to_company(&self, entitlement: &Entitlement,
                            created_by: UserId) -> anyhow::Result<()> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query(
            "INSERT INTO entitlements (id,company_id, name, created_by)
            VALUES ($1, $2, $3, $4)",
        ).bind(entitlement.id())
            .bind(entitlement.company_id())
        .bind(entitlement.name().to_string())
            .bind(created_by)
        .execute(&mut *transaction)
        .await
            .context("Failed to insert entitlement")?;

        sqlx::query(
            "INSERT INTO tiers (id, name, company_id, entitlement_id, created_by)
                SELECT tier.id, tier.name, $2, $3, $4
                 FROM jsonb_to_recordset($1::jsonb) AS tier(id uuid, name text)"
        ).bind(sqlx::types::Json(entitlement.tiers()))
            .bind(entitlement.company_id())
            .bind(entitlement.id())
            .bind(created_by)
            .execute(&mut *transaction)
            .await
            .context("Failed to insert tier")?;
        transaction.commit().await.context("Failed to commit transaction")?;
        Ok(())
    }

    async fn delete(&self, id: EntitlementId, requestor_id: UserId, company_id: CompanyId) -> anyhow::Result<()> {
        let mut transaction = self.pool.begin().await?;
        let records = sqlx::query_scalar::<_, EntitlementId>(
            "SELECT id FROM entitlements e
            WHERE e.id = $1 AND company_id = $2
            FOR UPDATE"
        )
            .bind(id)
            .bind(company_id)
            .fetch_all(&mut *transaction)
            .await
            .context("Entitlement query failed")?;
        anyhow::ensure!(!records.is_empty(),"Cannot delete empty entitlements");
        anyhow::ensure!(records.len()==1,"Unexpected number of rows");
        anyhow::ensure!(records[0]==id,"Entitlement ID mismatch");

        sqlx::query(
            "DELETE FROM tiers
     WHERE entitlement_id = $1 AND company_id = $2"
        )
            .bind(id)
            .bind(company_id)
            .execute(&mut *transaction)
            .await
            .context("Failed to delete entitlement tiers")?;
        let result = sqlx::query(
            "DELETE FROM entitlements e WHERE id = $1"
        )
            .bind(id)
        .execute(&mut *transaction)
        .await
            .context("Failed to delete entitlement")?;

        anyhow::ensure!(result.rows_affected() == 1,"Unexpected number of rows");
        transaction.commit().await.context("Failed to commit transaction")?;
        Ok(())
    }

    async fn delete_tier(&self, id: EntitlementId, tier_id: TierId, requestor_id: UserId) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        let records = sqlx::query_scalar::<_, TierId>(
                "SELECT id FROM tiers t
                WHERE t.id = $1 AND t.entitlement_id = $2
                FOR UPDATE"
            ).bind(tier_id)
            .bind(id)
            .fetch_all(&mut *tx)
            .await
            .context("Failed to find tier")?;
        anyhow::ensure!(!records.is_empty(),"Cannot delete empty entitlements");
        anyhow::ensure!(records.len()==1,"Unexpected number of rows");
        anyhow::ensure!(records[0]==tier_id,"Entitlement ID mismatch");
        let result = sqlx::query(
            "DELETE FROM tiers t
                WHERE t.id = $1 AND t.entitlement_id = $2"
        )
            .bind(tier_id)
            .bind(id)
            .execute(&mut *tx)
            .await
            .context("Failed to delete tier")?;
        anyhow::ensure!(result.rows_affected()==1,"Unexpected number of rows");
        tx.commit().await.context("Failed to commit transaction")?;
        Ok(())
    }

    async fn grant_access(&self, entitlement: &Entitlement, tier_id: TierId, user_id: UserId, requestor_id: UserId) -> anyhow::Result<()> {
        let id = Uuid::new_v4();
         sqlx::query(
            "INSERT INTO entitlement_grants (id, entitlement_id, tier_id, user_id, granted_by)
                VALUES ($1, $2, $3, $4, $5)"
        )
            .bind(id)
            .bind(entitlement.id())
        .bind(tier_id)
        .bind(user_id)
        .bind(requestor_id)
            .execute(&self.pool)
        .await
        .context("Failed to insert access to entitlement grants")?;
        Ok(())
    }

    async fn remove_access(&self, entitlement: &Entitlement, user_id: UserId, requestor_id: UserId) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "DELETE FROM entitlement_grants
     WHERE user_id = $1 AND entitlement_id = $2"
        )
            .bind(user_id)
            .bind(entitlement.id())
            .execute(&mut *tx)
            .await
            .context("Failed to revoke grant")?;

        anyhow::ensure!(
    result.rows_affected() == 1,
    "Expected exactly one grant to be deleted"
);

        tx.commit().await?;

        Ok(())
    }

    async fn change_access_tier(&self, entitlement: &Entitlement, user_id: UserId, current_tier_id: TierId, new_tier_id: TierId, requestor_id: UserId) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        let delete_query = sqlx::query(
            "DELETE FROM entitlement_grants
     WHERE user_id = $1 AND entitlement_id = $2 AND tier_id = $3"
        )
            .bind(user_id)
            .bind(entitlement.id())
            .bind(current_tier_id)
            .execute(&mut *tx)
            .await
            .context("Failed to revoke grant")?;
        // anyhow::ensure!(!delete_query.is_empty(),"Unexpected number of rows");
        anyhow::ensure!(delete_query.rows_affected() == 1,"Expected exactly one grant to be deleted");
        let id = Uuid::new_v4();
        let insert_query = sqlx::query(
            "INSERT INTO entitlement_grants (id, entitlement_id, tier_id, user_id, granted_by)
                VALUES ($1, $2, $3, $4, $5)"
        )
            .bind(id)
            .bind(entitlement.id())
            .bind(new_tier_id)
            .bind(user_id)
            .bind(requestor_id)
            .execute(&mut *tx)
            .await
            .context("Failed to insert access to entitlement grants")?;
        anyhow::ensure!(
    insert_query.rows_affected() == 1,
    "Expected exactly one grant to be inserted"
);

        tx.commit().await.context("Failed to commit tier change")?;


        Ok(())
    }
    
}
