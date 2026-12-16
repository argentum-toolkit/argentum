#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Guest,
    Member,
}

pub trait TokenVerifierTrait: Send + Sync {
    fn verify(&self, kind: TokenKind, token: &str) -> bool;
}
