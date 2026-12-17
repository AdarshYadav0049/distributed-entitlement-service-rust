use crate::domain::entities::company::{Company, CompanyId};
use crate::domain::entities::user::User;

pub(crate) trait CompanyRepository {
    async fn find(&self, id: CompanyId) -> anyhow::Result<Option<Company>>;
    async fn find_by_name(&self, name: &str) -> anyhow::Result<Option<Company>>;
    async fn save_with_admin(&self, company: &Company, admin: &User) -> anyhow::Result<()>;
}