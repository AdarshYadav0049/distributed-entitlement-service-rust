use crate::domain::entities::company::CompanyId;
use crate::domain::entities::entitlements::{Entitlement, EntitlementId, TierId};
use crate::domain::entities::user::UserId;

pub(crate) trait EntitlementRepository{
    async fn find(&self, id: EntitlementId) -> anyhow::Result<Option<Entitlement>>;
    async fn add_to_company(&self, entitlement: &Entitlement,
                            created_by: UserId) -> anyhow::Result<()>;
    async fn delete(&self, id: EntitlementId, requestor_id: UserId, company_id: CompanyId) -> anyhow::Result<()>;
    async fn delete_tier(&self, id: EntitlementId, tier_id: TierId, requestor_id: UserId) -> anyhow::Result<()>;
    async fn grant_access(&self, entitlement: &Entitlement, tier_id:TierId, user_id: UserId, requestor_id: UserId) -> anyhow::Result<()>;
    async fn remove_access(&self, entitlement: &Entitlement, user_id: UserId, requestor_id: UserId) -> anyhow::Result<()>;
    async fn change_access_tier(&self, entitlement: &Entitlement, user_id: UserId, current_tier_id:TierId, new_tier_id:TierId, requestor_id: UserId) -> anyhow::Result<()>;
}
