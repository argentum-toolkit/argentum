use argentum_standard_business::data_type::id::Id;
use jiff::Timestamp;

use crate::entity::user::User;
use crate::entity::user::User::{Guest, Member};
use crate::repository::session_repository::{SessionRepositoryError, SessionRepositoryTrait};
use crate::repository::user_repository::{
    ExternalUserError, GuestUserRepositoryTrait, MemberRepositoryTrait,
};
use crate::service::{TokenKind, TokenVerifierTrait};
use std::sync::Arc;

pub struct UserAuthenticatesWithTokenUc<I>
where
    I: Id,
{
    guest_repository: Arc<dyn GuestUserRepositoryTrait<Id = I>>,
    member_repository: Arc<dyn MemberRepositoryTrait<Id = I>>,
    session_repository: Arc<dyn SessionRepositoryTrait<Id = I>>,
    token_verifier: Arc<dyn TokenVerifierTrait>,
}

impl<I> UserAuthenticatesWithTokenUc<I>
where
    I: Id,
{
    pub fn new(
        member_repository: Arc<dyn MemberRepositoryTrait<Id = I>>,
        guest_repository: Arc<dyn GuestUserRepositoryTrait<Id = I>>,
        session_repository: Arc<dyn SessionRepositoryTrait<Id = I>>,
        token_verifier: Arc<dyn TokenVerifierTrait>,
    ) -> Self {
        Self {
            guest_repository,
            member_repository,
            session_repository,
            token_verifier,
        }
    }

    pub async fn execute(
        &self,
        kind: TokenKind,
        token: &str,
    ) -> Result<User<I>, AuthenticationError> {
        if !self.token_verifier.verify(kind, token) {
            return Err(AuthenticationError::WrongToken);
        }

        let now = Timestamp::now();
        let session = match self.session_repository.find_by_token(token).await? {
            Some(s) if !s.is_expired(now) => s,
            _ => return Err(AuthenticationError::WrongToken),
        };

        match kind {
            TokenKind::Guest => match self.guest_repository.find(session.user_id).await? {
                Some(guest) => Ok(Guest(guest)),
                None => Err(AuthenticationError::UserNotFound),
            },
            TokenKind::Member => match self.member_repository.find(session.user_id).await? {
                Some(member) => Ok(Member(member)),
                None => Err(AuthenticationError::UserNotFound),
            },
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum AuthenticationError {
    #[error("User not found")]
    UserNotFound,

    #[error("Wrong token")]
    WrongToken,

    #[error("User repository error")]
    UserRepositoryError(
        #[source]
        #[from]
        ExternalUserError,
    ),

    #[error("Session repository error")]
    SessionRepositoryError(
        #[source]
        #[from]
        SessionRepositoryError,
    ),
}

#[cfg(test)]
mod tests {
    use argentum_standard_business::data_type::EmailAddress;
    use argentum_standard_business::data_type::id::{IdFactory, UIntId};

    use crate::data_type::builder::NameBuilder;
    use crate::entity::session::Session;
    use crate::entity::user::{Guest, Member, User};
    use crate::mock::repository::guest_repository_mock::GuestRepositoryMock;
    use crate::mock::repository::member_repository_mock::MemberRepositoryMock;
    use crate::mock::repository::session_repository_mock::SessionRepositoryMock;
    use crate::mock::service::TokenVerifierMock;
    use crate::repository::session_repository::SessionRepositoryTrait;
    use crate::repository::user_repository::{GuestUserRepositoryTrait, MemberRepositoryTrait};
    use crate::service::{TokenKind, TokenVerifierTrait};
    use crate::use_case::user_authenticates_with_token::AuthenticationError;
    use crate::use_case::user_authenticates_with_token::UserAuthenticatesWithTokenUc;
    use argentum_standard_business::mock::data_type::id_factory::IdFactoryMock;
    use jiff::{SignedDuration, Timestamp};
    use std::sync::Arc;

    struct StubTokenVerifier {
        accept: bool,
    }

    impl TokenVerifierTrait for StubTokenVerifier {
        fn verify(&self, _kind: TokenKind, _token: &str) -> bool {
            self.accept
        }
    }

    fn test_member(id: UIntId) -> Member<UIntId> {
        Member::new(
            id,
            NameBuilder::new("Dionne")
                .last(Some("Morrison"))
                .try_build()
                .expect("Name should be valid"),
            EmailAddress::try_new("aa@a.com").expect("Email should be valid"),
            true,
        )
    }

    #[tokio::test]
    async fn test_authenticates_with_token() -> Result<(), String> {
        let member_repository = Arc::new(MemberRepositoryMock::new());
        let session_repository = Arc::new(SessionRepositoryMock::new());
        let id_factory = IdFactoryMock::new();

        //Data
        let member_id = id_factory.create();
        let session_id = id_factory.create();
        let token = "test-token";
        let authenticated_user = test_member(member_id);

        member_repository
            .create(&authenticated_user)
            .await
            .map_err(|e| format!("Can't save a member: {}", e))?;
        session_repository
            .save(&Session::new(session_id, member_id, token))
            .await
            .map_err(|e| format!("Can't save a session: {}", e))?;

        //Test
        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            Arc::new(GuestRepositoryMock::new()),
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        match uc.execute(TokenKind::Member, token).await {
            Ok(User::Member(m)) => {
                assert_eq!(m.id.to_string(), member_id.clone().to_string());
                Ok(())
            }
            Ok(User::Guest(_)) => Err("Return's guest. Not authenticated".into()),
            Err(e) => Err(format!("User is not authenticated: Error: {}", e)),
        }
    }

    #[tokio::test]
    async fn test_authenticates_with_token_should_returns_error_if_token_invalid()
    -> Result<(), &'static str> {
        let id_factory = Arc::new(IdFactoryMock::new());
        let guest_repository = Arc::new(GuestRepositoryMock::new());
        let member_repository = Arc::new(MemberRepositoryMock::new());
        let session_repository = Arc::new(SessionRepositoryMock::new());

        //Data
        let user_id = id_factory.create();
        let session_id = id_factory.create();
        let token = "test-token";
        let authenticated_user = test_member(user_id);
        let session = Session::new(session_id, user_id, token);

        //Prefilling
        member_repository
            .create(&authenticated_user)
            .await
            .expect("Can't save a user");
        session_repository
            .save(&session)
            .await
            .expect("Can't save a session");

        //Test
        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            guest_repository,
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        let result = uc.execute(TokenKind::Member, "wrong-test-token").await;

        match result {
            Ok(_) => {
                return Err("Shpould return error, not an user");
            }
            Err(e) => match e {
                AuthenticationError::WrongToken => return Ok(()),
                _ => {
                    return Err("Invalid response status");
                }
            },
        }
    }

    #[tokio::test]
    async fn test_authenticates_with_token_should_returns_error_if_user_doesnt_exist()
    -> Result<(), String> {
        let guest_repository = Arc::new(GuestRepositoryMock::new());
        let session_repository = Arc::new(SessionRepositoryMock::new());
        let id_factory = IdFactoryMock::new();

        //Data
        let user_id = id_factory.create();
        let session_id = id_factory.create();
        let token = "guest";
        let session = Session::new(session_id, user_id, token);

        //Prefilling
        session_repository
            .save(&session)
            .await
            .expect("Can't save a session");

        //Test
        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        let result = uc.execute(TokenKind::Guest, token).await;

        match result {
            Ok(_) => {
                return Err("Should return error, not an user".into());
            }
            Err(e) => match e {
                AuthenticationError::UserNotFound => return Ok(()),
                _ => {
                    return Err(format!("Invalid response status. Error: {}", e));
                }
            },
        }
    }

    #[tokio::test]
    async fn test_token_rejected_by_verifier_is_wrong_token() -> Result<(), String> {
        let (guest_repository, session_repository) =
            guest_setup(SignedDuration::from_hours(24 * 90)).await?;

        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository,
            Arc::new(StubTokenVerifier { accept: false }),
        );

        match uc.execute(TokenKind::Guest, "guest").await {
            Err(AuthenticationError::WrongToken) => Ok(()),
            Err(e) => Err(format!("Unexpected error: {}", e)),
            Ok(_) => Err("Token rejected by verifier should not authenticate".into()),
        }
    }

    async fn guest_setup(
        expires_in: SignedDuration,
    ) -> Result<
        (
            Arc<GuestRepositoryMock<UIntId>>,
            Arc<SessionRepositoryMock<UIntId>>,
        ),
        String,
    > {
        let guest_repository = Arc::new(GuestRepositoryMock::new());
        let session_repository = Arc::new(SessionRepositoryMock::new());
        let id_factory = IdFactoryMock::new();

        let guest_id = id_factory.create();
        let mut session = Session::new(id_factory.create(), guest_id, "guest");
        session.expires_at = Timestamp::now() + expires_in;

        guest_repository
            .save(&Guest::new(guest_id))
            .await
            .map_err(|e| format!("Can't save a guest: {}", e))?;
        session_repository
            .save(&session)
            .await
            .map_err(|e| format!("Can't save a session: {}", e))?;

        Ok((guest_repository, session_repository))
    }

    async fn member_setup(
        expires_in: SignedDuration,
    ) -> Result<
        (
            Arc<MemberRepositoryMock<UIntId>>,
            Arc<SessionRepositoryMock<UIntId>>,
        ),
        String,
    > {
        let member_repository = Arc::new(MemberRepositoryMock::new());
        let session_repository = Arc::new(SessionRepositoryMock::new());
        let id_factory = IdFactoryMock::new();

        let member_id = id_factory.create();
        let mut session = Session::new(id_factory.create(), member_id, "member");
        session.expires_at = Timestamp::now() + expires_in;

        member_repository
            .create(&test_member(member_id))
            .await
            .map_err(|e| format!("Can't save a member: {}", e))?;
        session_repository
            .save(&session)
            .await
            .map_err(|e| format!("Can't save a session: {}", e))?;

        Ok((member_repository, session_repository))
    }

    #[tokio::test]
    async fn test_guest_with_valid_session_is_authenticated() -> Result<(), String> {
        let (guest_repository, session_repository) =
            guest_setup(SignedDuration::from_hours(24 * 90)).await?;

        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        match uc.execute(TokenKind::Guest, "guest").await {
            Ok(User::Guest(_)) => Ok(()),
            Ok(User::Member(_)) => Err("Returned member instead of guest".into()),
            Err(e) => Err(format!("Guest is not authenticated: {}", e)),
        }
    }

    #[tokio::test]
    async fn test_guest_with_expired_session_is_rejected() -> Result<(), String> {
        let (guest_repository, session_repository) =
            guest_setup(-SignedDuration::from_secs(1)).await?;

        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        match uc.execute(TokenKind::Guest, "guest").await {
            Err(AuthenticationError::WrongToken) => Ok(()),
            Err(e) => Err(format!("Unexpected error: {}", e)),
            Ok(_) => Err("Expired session should not authenticate".into()),
        }
    }

    #[tokio::test]
    async fn test_guest_authentication_does_not_extend_session() -> Result<(), String> {
        let (guest_repository, session_repository) =
            guest_setup(SignedDuration::from_hours(24 * 89)).await?;

        let expires_before = session_repository
            .find_by_token("guest")
            .await
            .map_err(|e| format!("Can't load session: {}", e))?
            .ok_or("Session not found")?
            .expires_at;

        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository.clone(),
            Arc::new(TokenVerifierMock::new()),
        );

        uc.execute(TokenKind::Guest, "guest")
            .await
            .map_err(|e| format!("Guest is not authenticated: {}", e))?;

        let expires_after = session_repository
            .find_by_token("guest")
            .await
            .map_err(|e| format!("Can't load session: {}", e))?
            .ok_or("Session not found")?
            .expires_at;
        assert_eq!(expires_after, expires_before);
        Ok(())
    }

    #[tokio::test]
    async fn test_member_with_valid_session_is_authenticated() -> Result<(), String> {
        let (member_repository, session_repository) =
            member_setup(SignedDuration::from_hours(24 * 90)).await?;

        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            Arc::new(GuestRepositoryMock::new()),
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        match uc.execute(TokenKind::Member, "member").await {
            Ok(User::Member(_)) => Ok(()),
            Ok(User::Guest(_)) => Err("Returned guest instead of member".into()),
            Err(e) => Err(format!("Member is not authenticated: {}", e)),
        }
    }

    #[tokio::test]
    async fn test_member_with_expired_session_is_rejected() -> Result<(), String> {
        let (member_repository, session_repository) =
            member_setup(-SignedDuration::from_secs(1)).await?;

        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            Arc::new(GuestRepositoryMock::new()),
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        match uc.execute(TokenKind::Member, "member").await {
            Err(AuthenticationError::WrongToken) => Ok(()),
            Err(e) => Err(format!("Unexpected error: {}", e)),
            Ok(_) => Err("Expired member session should not authenticate".into()),
        }
    }

    #[tokio::test]
    async fn test_member_authentication_does_not_extend_session() -> Result<(), String> {
        let (member_repository, session_repository) =
            member_setup(SignedDuration::from_hours(24 * 89)).await?;

        let expires_before = session_repository
            .find_by_token("member")
            .await
            .map_err(|e| format!("Can't load session: {}", e))?
            .ok_or("Session not found")?
            .expires_at;

        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            Arc::new(GuestRepositoryMock::new()),
            session_repository.clone(),
            Arc::new(TokenVerifierMock::new()),
        );

        uc.execute(TokenKind::Member, "member")
            .await
            .map_err(|e| format!("Member is not authenticated: {}", e))?;

        let expires_after = session_repository
            .find_by_token("member")
            .await
            .map_err(|e| format!("Can't load session: {}", e))?
            .ok_or("Session not found")?
            .expires_at;
        assert_eq!(expires_after, expires_before);
        Ok(())
    }
}
