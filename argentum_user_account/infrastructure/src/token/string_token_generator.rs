use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
use argentum_user_account_business::token::{GuestGeneratorTrait, MemberGeneratorTrait};
use uuid::Uuid;

pub struct StringTokenGenerator {}

impl StringTokenGenerator {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {}
    }
}

fn secure_token() -> String {
    // Three UUIDv4 values provide 366 bits of entropy from the OS random source.
    format!(
        "{}{}{}",
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple()
    )
}

impl MemberGeneratorTrait for StringTokenGenerator {
    type Id = UniqueId;

    fn generate(&self, _user_id: Self::Id) -> String {
        secure_token()
    }
}

impl GuestGeneratorTrait for StringTokenGenerator {
    type Id = UniqueId;

    fn generate(&self, _user_id: Self::Id) -> String {
        secure_token()
    }
}

#[cfg(test)]
mod tests {
    use super::StringTokenGenerator;
    use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
    use argentum_user_account_business::token::GuestGeneratorTrait;

    #[test]
    fn generates_fixed_length_unique_tokens() {
        let generator = StringTokenGenerator::new();
        let user_id = UniqueId::new();
        let token1 = generator.generate(user_id);
        let token2 = generator.generate(user_id);

        assert_eq!(token1.len(), 96);
        assert_ne!(token1, token2);
        assert!(token1.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}
