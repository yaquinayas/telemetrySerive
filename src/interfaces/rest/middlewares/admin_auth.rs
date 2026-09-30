use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

use crate::application::auth::TokenValidator;

#[derive(Clone)]
pub struct AdminAuthState {
    token_validator: Arc<dyn TokenValidator>,
    permission_id: Arc<str>,
}

impl AdminAuthState {
    pub fn new(token_validator: Arc<dyn TokenValidator>, permission_id: String) -> Self {
        Self {
            token_validator,
            permission_id: permission_id.into(),
        }
    }
}

#[derive(Serialize)]
struct AuthErrorResponse {
    error: &'static str,
}

pub async fn require_admin_permission(
    State(state): State<AdminAuthState>,
    request: Request,
    next: Next,
) -> Response {
    let Some(token) = extract_bearer_token(request.headers()) else {
        return auth_error(StatusCode::UNAUTHORIZED, "bearer token required");
    };

    if let Err(status) = validate_admin_permission(&state, token) {
        let message = if status == StatusCode::FORBIDDEN {
            "admin permission required"
        } else {
            "invalid or expired token"
        };
        return auth_error(status, message);
    }

    next.run(request).await
}

fn validate_admin_permission(state: &AdminAuthState, token: &str) -> Result<(), StatusCode> {
    let user = state
        .token_validator
        .validate(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    if !user.has_permission(&state.permission_id) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(())
}

fn extract_bearer_token(headers: &axum::http::HeaderMap) -> Option<&str> {
    let authorization = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = authorization.split_once(' ')?;

    if !scheme.eq_ignore_ascii_case("Bearer") || token.is_empty() {
        return None;
    }

    Some(token)
}

fn auth_error(status: StatusCode, message: &'static str) -> Response {
    (status, Json(AuthErrorResponse { error: message })).into_response()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::StatusCode;
    use axum::http::{header, HeaderMap, HeaderValue};
    use uuid::Uuid;

    use crate::{
        application::auth::{AuthError, TokenValidator},
        domain::auth::AuthUser,
    };

    use super::{extract_bearer_token, validate_admin_permission, AdminAuthState};

    struct StubTokenValidator {
        permissions: Vec<String>,
    }

    impl TokenValidator for StubTokenValidator {
        fn validate(&self, _token: &str) -> Result<AuthUser, AuthError> {
            Ok(AuthUser {
                user_id: Uuid::new_v4(),
                email: "admin@example.com".to_string(),
                perms: self.permissions.clone(),
            })
        }
    }

    fn auth_state(permissions: Vec<&str>) -> AdminAuthState {
        AdminAuthState::new(
            Arc::new(StubTokenValidator {
                permissions: permissions.into_iter().map(str::to_string).collect(),
            }),
            "activitytracking.admin".to_string(),
        )
    }

    #[test]
    fn extracts_bearer_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer token-value"),
        );

        assert_eq!(extract_bearer_token(&headers), Some("token-value"));
    }

    #[test]
    fn rejects_non_bearer_authorization() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Basic credentials"),
        );

        assert_eq!(extract_bearer_token(&headers), None);
    }

    #[test]
    fn accepts_configured_admin_permission() {
        assert_eq!(
            validate_admin_permission(&auth_state(vec!["activitytracking.admin"]), "token"),
            Ok(())
        );
    }

    #[test]
    fn rejects_authenticated_user_without_admin_permission() {
        assert_eq!(
            validate_admin_permission(&auth_state(vec!["another.permission"]), "token"),
            Err(StatusCode::FORBIDDEN)
        );
    }
}
