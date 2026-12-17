use std::future::Future;
use std::fmt;

use crate::domain::entities::user::{User, UserId};

#[derive(Debug)]
pub(crate) struct DuplicateEmail;

impl fmt::Display for DuplicateEmail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Email is already registered")
    }
}

impl std::error::Error for DuplicateEmail {}

// The use case owns this contract. Any storage adapter can implement it.
pub(crate) trait UserRepository {
    fn email_exists(&self, email: &str) -> impl Future<Output = anyhow::Result<bool>> + Send;
    fn save(&self, user: &User) -> impl Future<Output = anyhow::Result<()>> + Send;
    fn find(&self, id: UserId) -> impl Future<Output = anyhow::Result<Option<User>>> + Send;
    
    fn find_by_email(&self, email: &str) -> impl Future<Output = anyhow::Result<Option<User>>> + Send;
}
