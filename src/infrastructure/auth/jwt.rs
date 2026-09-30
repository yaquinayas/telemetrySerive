use jsonwebtoken::{
    decode,
    errors::{Error as JwtError, ErrorKind},
    Algorithm, DecodingKey, Validation,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
};

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    perms: Vec<String>,
    exp: usize,
    aud: String,
    iss: String,
}

pub struct JwtRs256Validator {
    decoding_key: DecodingKey,
}

impl JwtRs256Validator {
    pub fn from_pem(public_pem: &[u8]) -> Result<Self, AuthError> {
        let decoding_key =
            DecodingKey::from_rsa_pem(public_pem).map_err(|_| AuthError::InvalidToken)?;

        Ok(Self { decoding_key })
    }
}

impl TokenValidator for JwtRs256Validator {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError> {
        let mut validation = Validation::new(Algorithm::RS256);

        validation.set_required_spec_claims(&["exp", "iat", "sub"]);
        validation.set_audience(&["authClients"]);
        validation.set_issuer(&["authService"]);
        validation.leeway = 60;

        let data = decode::<Claims>(token, &self.decoding_key, &validation).map_err(|error| {
            tracing::error!("JWT validation error: {:?}", error);
            map_decode_error(error)
        })?;

        Ok(AuthUser {
            user_id: Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::InvalidToken)?,
            email: data.claims.email,
            perms: data.claims.perms,
        })
    }
}

fn map_decode_error(error: JwtError) -> AuthError {
    match error.kind() {
        ErrorKind::ExpiredSignature => AuthError::Expired,
        _ => AuthError::InvalidToken,
    }
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::errors::{Error as JwtError, ErrorKind};

    use crate::application::auth::AuthError;

    use super::{map_decode_error, JwtRs256Validator};

    #[test]
    fn rejects_invalid_public_key_pem() {
        let result = JwtRs256Validator::from_pem(b"not-a-public-key");

        assert!(matches!(result, Err(AuthError::InvalidToken)));
    }

    #[test]
    fn maps_expired_signature_to_expired_error() {
        let error = JwtError::from(ErrorKind::ExpiredSignature);

        assert_eq!(map_decode_error(error), AuthError::Expired);
    }

    #[test]
    fn maps_other_decode_errors_to_invalid_token() {
        let error = JwtError::from(ErrorKind::InvalidSignature);

        assert_eq!(map_decode_error(error), AuthError::InvalidToken);
    }
}
