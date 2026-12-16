use crate::data_type::AuthHeaderParams;
use crate::data_type::Cookie;
use crate::data_type::error::{HttpError, InternalServerError, Unauthorized};
use argentum_standard_business::data_type::id::Id;
use argentum_user_business::entity::user::User;
use argentum_user_business::service::TokenKind;
use argentum_user_business::use_case::user_authenticates_with_token::{
    AuthenticationError, UserAuthenticatesWithTokenUc,
};
use std::sync::Arc;

const GUEST_SESSION_COOKIE: &str = "ag_guest_session_token";
const MEMBER_SESSION_COOKIE: &str = "ag_member_session_token";

fn token_kind_by_cookie_name(name: &str) -> Option<TokenKind> {
    match name {
        GUEST_SESSION_COOKIE => Some(TokenKind::Guest),
        MEMBER_SESSION_COOKIE => Some(TokenKind::Member),
        _ => None,
    }
}

pub struct BearerAuthenticator<I>
where
    I: Id,
{
    uc: Arc<UserAuthenticatesWithTokenUc<I>>,
}

impl<I> BearerAuthenticator<I>
where
    I: Id,
{
    pub fn new(uc: Arc<UserAuthenticatesWithTokenUc<I>>) -> Self {
        Self { uc }
    }

    pub async fn auth(&self, headers: &AuthHeaderParams) -> Result<User<I>, HttpError> {
        let header = headers.authorization.clone();

        match header.find("Bearer ") {
            Some(0) => (),
            _ => {
                return Err(HttpError::Unauthorized(Unauthorized::new(
                    "The expected format of `Authorization` header is `Bearer {token}`",
                )));
            }
        }

        let token: String = header.chars().skip(7).collect();

        self.auth_token(TokenKind::Member, &token).await
    }

    pub async fn auth_tokens(&self, cookies: &[Cookie]) -> Result<User<I>, HttpError> {
        for cookie in cookies {
            let Some(kind) = token_kind_by_cookie_name(&cookie.name) else {
                continue;
            };

            match self.auth_token(kind, &cookie.value).await {
                Ok(user) => return Ok(user),
                Err(HttpError::Unauthorized(_)) => {}
                Err(error) => return Err(error),
            }
        }

        Err(HttpError::Unauthorized(Unauthorized::new(
            "can't authenticate",
        )))
    }

    async fn auth_token(&self, kind: TokenKind, token: &str) -> Result<User<I>, HttpError> {
        match self.uc.execute(kind, token).await {
            Ok(user) => Ok(user),
            Err(AuthenticationError::UserNotFound) | Err(AuthenticationError::WrongToken) => Err(
                HttpError::Unauthorized(Unauthorized::new("can't authenticate")),
            ),
            Err(e) => Err(HttpError::InternalServerError(InternalServerError::new(
                Arc::new(e),
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BearerAuthenticator;
    use crate::data_type::Cookie;
    use argentum_standard_business::data_type::EmailAddress;
    use argentum_standard_business::data_type::id::{IdFactory, UIntId};
    use argentum_standard_business::mock::data_type::id_factory::IdFactoryMock;
    use argentum_user_business::data_type::builder::NameBuilder;
    use argentum_user_business::entity::session::Session;
    use argentum_user_business::entity::user::{Guest, Member, User};
    use argentum_user_business::mock::repository::guest_repository_mock::GuestRepositoryMock;
    use argentum_user_business::mock::repository::member_repository_mock::MemberRepositoryMock;
    use argentum_user_business::mock::repository::session_repository_mock::SessionRepositoryMock;
    use argentum_user_business::mock::service::TokenVerifierMock;
    use argentum_user_business::repository::session_repository::SessionRepositoryTrait;
    use argentum_user_business::repository::user_repository::{
        GuestUserRepositoryTrait, MemberRepositoryTrait,
    };
    use argentum_user_business::use_case::user_authenticates_with_token::UserAuthenticatesWithTokenUc;
    use std::sync::Arc;

    const MEMBER_TOKEN: &str = "member-token";
    const GUEST_COOKIE: &str = "ag_guest_session_token";
    const MEMBER_COOKIE: &str = "ag_member_session_token";

    fn member(id: UIntId) -> Member<UIntId> {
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

    async fn authenticator_with_guest_session() -> Result<BearerAuthenticator<UIntId>, String> {
        let id_factory = IdFactoryMock::new();
        let guest_id = id_factory.create();

        let guest_repository = Arc::new(GuestRepositoryMock::new());
        guest_repository
            .save(&Guest::new(guest_id))
            .await
            .map_err(|e| format!("Can't save a guest: {}", e))?;
        let session_repository = Arc::new(SessionRepositoryMock::new());
        session_repository
            .save(&Session::new(id_factory.create(), guest_id, "guest"))
            .await
            .map_err(|e| format!("Can't save a session: {}", e))?;

        let uc = UserAuthenticatesWithTokenUc::new(
            Arc::new(MemberRepositoryMock::new()),
            guest_repository,
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        Ok(BearerAuthenticator::new(Arc::new(uc)))
    }

    async fn authenticator_with_member_session() -> Result<BearerAuthenticator<UIntId>, String> {
        let id_factory = IdFactoryMock::new();
        let member_id = id_factory.create();

        let member_repository = Arc::new(MemberRepositoryMock::new());
        member_repository
            .create(&member(member_id))
            .await
            .map_err(|e| format!("Can't save a member: {}", e))?;
        let session_repository = Arc::new(SessionRepositoryMock::new());
        session_repository
            .save(&Session::new(id_factory.create(), member_id, MEMBER_TOKEN))
            .await
            .map_err(|e| format!("Can't save a session: {}", e))?;

        let uc = UserAuthenticatesWithTokenUc::new(
            member_repository,
            Arc::new(GuestRepositoryMock::new()),
            session_repository,
            Arc::new(TokenVerifierMock::new()),
        );

        Ok(BearerAuthenticator::new(Arc::new(uc)))
    }

    #[tokio::test]
    async fn guest_cookie_returns_guest() -> Result<(), String> {
        let authenticator = authenticator_with_guest_session().await?;

        let user = authenticator
            .auth_tokens(&[Cookie::new(GUEST_COOKIE, "guest")])
            .await
            .map_err(|_| "Guest is not authenticated".to_string())?;

        assert!(matches!(user, User::Guest(_)));
        Ok(())
    }

    #[tokio::test]
    async fn member_cookie_returns_member() -> Result<(), String> {
        let authenticator = authenticator_with_member_session().await?;

        let user = authenticator
            .auth_tokens(&[Cookie::new(MEMBER_COOKIE, MEMBER_TOKEN)])
            .await
            .map_err(|_| "Member is not authenticated".to_string())?;

        assert!(matches!(user, User::Member(_)));
        Ok(())
    }

    #[tokio::test]
    async fn first_invalid_candidate_is_skipped_in_favor_of_next_valid_one() -> Result<(), String> {
        let authenticator = authenticator_with_guest_session().await?;

        let user = authenticator
            .auth_tokens(&[
                Cookie::new(MEMBER_COOKIE, "wrong-token"),
                Cookie::new(GUEST_COOKIE, "guest"),
            ])
            .await
            .map_err(|_| "Second candidate is not authenticated".to_string())?;

        assert!(matches!(user, User::Guest(_)));
        Ok(())
    }
}
