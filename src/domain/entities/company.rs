use uuid::Uuid;
use crate::domain::entities::user::UserId;
use anyhow::Result;
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct CompanyId(Uuid);

impl CompanyId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}



#[derive(sqlx::FromRow,Debug,PartialEq, Eq)]
pub struct Company {
    id:CompanyId,
    name: String,
}

impl Company {
    pub fn new(name:String) -> Result<Self> {
        let id = CompanyId::new(Uuid::new_v4());
        anyhow::ensure!(!name.is_empty(), "Name is required");
        Ok(Self{id,name})
    }
    pub fn id(&self) -> CompanyId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}
