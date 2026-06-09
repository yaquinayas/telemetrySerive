use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {

    pub user_id: Uuid,

    pub roles: Vec<String>,
}