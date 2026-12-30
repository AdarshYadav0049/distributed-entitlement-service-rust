use std::collections::HashSet;
use uuid::Uuid;
use crate::domain::entities::company::CompanyId;
use anyhow::{ensure, Result};
#[derive(Debug,PartialEq,Eq,Hash,Clone,sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Role {
    Admin,
    User
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct EntitlementId(Uuid);

impl EntitlementId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, serde::Deserialize, serde::Serialize)]
#[sqlx(transparent)]
#[serde(transparent)]
pub struct TierId(Uuid);

impl TierId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}
#[derive(sqlx::FromRow)]
pub struct Entitlement {
    id: EntitlementId,
    name: String,
    company_id: CompanyId,
    #[sqlx(json)]
    tiers: Vec<Tier>,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Tier {
    id: TierId,
    entitlement_id: Uuid,
    name: String,
}

impl Entitlement {
    pub fn new(name: String, company_id: CompanyId,mut tiers: Vec<Tier>) -> Result<Self> {
        let name = name.to_lowercase();
        anyhow::ensure!(!name.is_empty(), "Empty entitlement name");
        anyhow::ensure!(!tiers.is_empty(), "empty tiers");
        let mut seen = HashSet::new();
        for tier in &mut tiers {
            let sanitized = tier.name.trim().to_lowercase();
            ensure!(!sanitized.is_empty(), "Empty entitlement name");
            tier.name = sanitized;
            ensure!(
                seen.insert(tier.name.as_str()),
                "Duplicate tier name: {}",
                tier.name
            );
        }
        Ok(
            Self{id:EntitlementId::new(Uuid::new_v4()),name,company_id,tiers}
        )
    }
    pub fn id(&self) -> EntitlementId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn company_id(&self) -> CompanyId {
        self.company_id
    }
    pub fn tiers(&self) -> &Vec<Tier> {
        &self.tiers
    }

}
