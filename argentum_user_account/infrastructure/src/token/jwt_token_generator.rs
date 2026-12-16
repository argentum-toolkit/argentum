use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
use argentum_user_account_business::token::{GuestGeneratorTrait, MemberGeneratorTrait};
use jiff::{Span, Timestamp};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::Serialize;
use uuid::Uuid;

const MIN_SECRET_LENGTH: usize = 32;

pub struct JwtTokenGenerator {
    secret: String,
    ttl: i64, //seconds
}

#[derive(Serialize)]
struct Claims {
    sub: String,
    exp: usize,
    jti: String,
}

impl JwtTokenGenerator {
    pub fn try_new(secret: &str, ttl: i64) -> Result<Self, &'static str> {
        if secret.as_bytes().len() < MIN_SECRET_LENGTH {
            return Err("JWT HMAC secret must be at least 32 bytes");
        }
        if ttl <= 0 {
            return Err("JWT token TTL must be positive");
        }

        Ok(Self {
            secret: secret.into(),
            ttl,
        })
    }

    fn generate_for(&self, user_id: UniqueId) -> String {
        let expiration = Timestamp::now()
            .checked_add(Span::new().seconds(self.ttl))
            .expect("JWT expiration timestamp is out of range")
            .as_second();

        let claims = Claims {
            sub: user_id.to_string(),
            exp: expiration as usize,
            jti: Uuid::new_v4().simple().to_string(),
        };

        let header = Header::new(Algorithm::HS256);
        encode(
            &header,
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .expect("Failed to generate JWT token")
    }
}

impl MemberGeneratorTrait for JwtTokenGenerator {
    type Id = UniqueId;

    fn generate(&self, user_id: Self::Id) -> String {
        self.generate_for(user_id)
    }
}

impl GuestGeneratorTrait for JwtTokenGenerator {
    type Id = UniqueId;

    fn generate(&self, user_id: Self::Id) -> String {
        self.generate_for(user_id)
    }
}

#[cfg(test)]
mod tests {
    use super::JwtTokenGenerator;
    use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
    use argentum_user_account_business::token::{GuestGeneratorTrait, MemberGeneratorTrait};
    use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
    use serde::Deserialize;

    const SECRET: &str = "a sufficiently long test secret of 32 bytes";

    #[derive(Deserialize)]
    struct TestClaims {
        sub: String,
        exp: usize,
        jti: String,
    }

    fn validation_without_exp() -> Validation {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;
        validation
    }

    #[test]
    fn requires_strong_secret_and_positive_ttl() {
        assert!(JwtTokenGenerator::try_new("too-short", 60).is_err());
        assert!(JwtTokenGenerator::try_new(&"s".repeat(32), 0).is_err());
        assert!(JwtTokenGenerator::try_new(&"s".repeat(32), -1).is_err());
        assert!(JwtTokenGenerator::try_new(&"s".repeat(32), 60).is_ok());
    }

    #[test]
    fn generates_hs256_jwt_with_expiration() {
        let generator = JwtTokenGenerator::try_new(SECRET, 60).expect("test key is strong enough");
        let user_id = UniqueId::new();
        let jwt = MemberGeneratorTrait::generate(&generator, user_id);
        let second_jwt = MemberGeneratorTrait::generate(&generator, user_id);
        assert_ne!(jwt, second_jwt);

        let decoded = decode::<TestClaims>(
            &jwt,
            &DecodingKey::from_secret(SECRET.as_bytes()),
            &validation_without_exp(),
        )
        .expect("JWT should have a valid signature");

        assert_eq!(decoded.header.alg, Algorithm::HS256);
        assert_eq!(decoded.claims.sub, user_id.to_string());
        assert!(decoded.claims.exp > 0);
        assert!(!decoded.claims.jti.is_empty());
    }

    #[test]
    fn guest_tokens_are_unique_and_signed_with_guest_secret() {
        let guest_secret = "guest test secret, at least 32 bytes long";
        let generator =
            JwtTokenGenerator::try_new(guest_secret, 60).expect("test key is strong enough");
        let user_id = UniqueId::new();
        let token1 = GuestGeneratorTrait::generate(&generator, user_id);
        let token2 = GuestGeneratorTrait::generate(&generator, user_id);

        assert_ne!(token1, token2);

        let decoded = decode::<TestClaims>(
            &token1,
            &DecodingKey::from_secret(guest_secret.as_bytes()),
            &validation_without_exp(),
        )
        .expect("guest JWT should be signed with the guest secret");
        assert_eq!(decoded.claims.sub, user_id.to_string());
        assert!(!decoded.claims.jti.is_empty());

        assert!(
            decode::<TestClaims>(
                &token1,
                &DecodingKey::from_secret(SECRET.as_bytes()),
                &validation_without_exp(),
            )
            .is_err()
        );
    }
}
