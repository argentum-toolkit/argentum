use crate::service::{TokenKind, TokenVerifierTrait};

#[derive(Default)]
pub struct TokenVerifierMock {}

impl TokenVerifierMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl TokenVerifierTrait for TokenVerifierMock {
    fn verify(&self, _kind: TokenKind, _token: &str) -> bool {
        true
    }
}
