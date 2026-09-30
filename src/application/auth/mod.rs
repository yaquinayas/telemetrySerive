use thiserror::Error;

use crate::domain::auth::AuthUser;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AuthError {
    #[error("invalid token")]
    InvalidToken,

    #[error("expired token")]
    Expired,
}

pub trait TokenValidator: Send + Sync {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError>;
}
