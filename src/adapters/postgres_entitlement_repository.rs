use anyhow::Context;
use sqlx::PgPool;

use crate::application::entitlement_repository::EntitlementRepository;
use crate::domain::entities::entitlements::{Entitlement, EntitlementId, TierId};
use crate::domain::entities::user::UserId;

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

    async fn add_to_company(&self, entitlement: &Entitlement) -> anyhow::Result<()> {
        sqlx::query("INSERT INTO entitlements (e)")

    }

    async fn delete(&self, id: EntitlementId) -> anyhow::Result<()> {
        todo!()
    }

    async fn delete_tier(&self, id: EntitlementId, tier_id: TierId) -> anyhow::Result<()> {
        todo!()
    }

    async fn grant_access(&self, entitlement: &Entitlement, tier_id: TierId, user_id: UserId) -> anyhow::Result<()> {
        todo!()
    }

    async fn remove_access(&self, entitlement: &Entitlement, user_id: UserId) -> anyhow::Result<()> {
        todo!()
    }

    async fn change_access_tier(&self, entitlement: &Entitlement, user_id: UserId, current_tier_id: TierId, new_tier_id: TierId) -> anyhow::Result<()> {
        todo!()
    }
}
