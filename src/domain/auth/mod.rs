use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub perms: Vec<String>,
}

impl AuthUser {
    pub fn has_permission(&self, permission_id: &str) -> bool {
        self.perms
            .iter()
            .any(|permission| permission == permission_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_exact_permission_id() {
        let user = AuthUser {
            user_id: Uuid::new_v4(),
            email: "admin@example.com".to_string(),
            perms: vec!["activitytracking.admin".to_string()],
        };

        assert!(user.has_permission("activitytracking.admin"));
        assert!(!user.has_permission("activitytracking"));
    }
}
