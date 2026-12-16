use argentum_user_business::service::{TokenKind, TokenVerifierTrait};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};

// Expiration is enforced by the session stored in the database, not by the JWT `exp` claim.
pub struct TokenVerifier {
    guest_key: DecodingKey,
    member_key: DecodingKey,
    validation: Validation,
}

impl TokenVerifier {
    pub fn new(guest_secret: impl AsRef<[u8]>, member_secret: impl AsRef<[u8]>) -> Self {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;
        validation.set_required_spec_claims::<&str>(&[]);

        Self {
            guest_key: DecodingKey::from_secret(guest_secret.as_ref()),
            member_key: DecodingKey::from_secret(member_secret.as_ref()),
            validation,
        }
    }
}

impl TokenVerifierTrait for TokenVerifier {
    fn verify(&self, kind: TokenKind, token: &str) -> bool {
        let key = match kind {
            TokenKind::Guest => &self.guest_key,
            TokenKind::Member => &self.member_key,
        };

        decode::<serde_json::Value>(token, key, &self.validation).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::TokenVerifier;
    use argentum_user_business::service::{TokenKind, TokenVerifierTrait};
    use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
    use serde::Serialize;

    const GUEST_SECRET: &str = "guest secret of at least thirty two bytes!!";
    const MEMBER_SECRET: &str = "member secret of at least thirty two bytes!";

    #[derive(Serialize)]
    struct Claims {
        sub: String,
        exp: usize,
    }

    fn sign(secret: &str, exp: usize) -> String {
        let claims = Claims {
            sub: "user".into(),
            exp,
        };
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .expect("test token should be encoded")
    }

    fn future_exp() -> usize {
        usize::MAX / 2
    }

    fn verifier() -> TokenVerifier {
        TokenVerifier::new(GUEST_SECRET, MEMBER_SECRET)
    }

    #[test]
    fn accepts_token_signed_with_secret_of_its_role() {
        let verifier = verifier();

        assert!(verifier.verify(TokenKind::Guest, &sign(GUEST_SECRET, future_exp())));
        assert!(verifier.verify(TokenKind::Member, &sign(MEMBER_SECRET, future_exp())));
    }

    #[test]
    fn rejects_token_signed_with_secret_of_another_role() {
        let verifier = verifier();

        assert!(!verifier.verify(TokenKind::Guest, &sign(MEMBER_SECRET, future_exp())));
        assert!(!verifier.verify(TokenKind::Member, &sign(GUEST_SECRET, future_exp())));
    }

    #[test]
    fn rejects_malformed_token() {
        let verifier = verifier();

        assert!(!verifier.verify(TokenKind::Guest, "not-a-jwt"));
        assert!(!verifier.verify(TokenKind::Member, ""));
    }

    #[test]
    fn ignores_expiration_claim() {
        let verifier = verifier();
        let expired = 1;

        assert!(verifier.verify(TokenKind::Guest, &sign(GUEST_SECRET, expired)));
        assert!(verifier.verify(TokenKind::Member, &sign(MEMBER_SECRET, expired)));
    }
}
