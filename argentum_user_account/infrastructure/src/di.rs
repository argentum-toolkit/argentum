use crate::db::{
    UserAccountSqlxPostgresAdapter,
    repository::{
        EmailConfirmationTokenRepository, PasswordCredentialRepository,
        RestorePasswordTokenRepository,
    },
};
use crate::rest::handler::{
    GuestRegistersHandler, GuestRequestsRestoreTokenHandler, GuestWithTokenChangesPasswordHandler,
    LogoutHandler, MemberDeletesAccountHandler, MemberLoginsWithPasswordHandler,
    MemberRegistersWithPasswordHandler, MemberVerifiesEmailHandler,
};
use crate::rest::transformer::{
    DtoToGuestRequestsRestoreTokenParams, DtoToGuestWithTokenChangesPasswordParams,
    DtoToMemberLoginsWithPasswordParams, DtoToMemberRegistersWithPasswordParams,
};
use crate::token::JwtTokenGenerator;

use argentum_db_infrastructure::slqx_postgres::SqlxPostgresAdapter;
use argentum_encryption_business::password::Encryptor;
use argentum_log_business::LoggerTrait;
use argentum_rest_infrastructure::service::CookieService;

use argentum_standard_business::{
    data_type::id::Id,
    di_container::{Container, DiError},
};
use argentum_standard_infrastructure::data_type::unique_id::UniqueId;

use argentum_user_account_business::repository::{
    email_confirmation_token_repository::EmailConfirmationTokenRepositoryTrait,
    password_credential_repository::PasswordCredentialRepositoryTrait,
    restore_password_token_repository::RestorePasswordTokenRepositoryTrait,
};

use argentum_user_account_business::token::{GuestGeneratorTrait, MemberGeneratorTrait};
use argentum_user_account_business::use_case::member_logs_out::MemberLogsOutUc;
use argentum_user_account_business::use_case::{
    guest_registers::GuestRegistersUc,
    member_confirms_email::MemberConfirmsEmailUcTrait,
    member_deletes_account::MemberDeletesAccountUc,
    member_logins_with_password::MemberLoginsWithPasswordUc,
    member_registers_with_password::MemberRegistersWithPasswordUc,
    restore_password::{
        guest_requests_restore_token::GuestRequestsRestoreTokenUc,
        guest_with_token_changes_password::GuestWithTokenChangesPasswordUc,
    },
};
use argentum_user_account_rest::{
    server::handler::{
        GuestRegistersTrait, GuestRequestsRestoreTokenTrait, GuestWithTokenChangesPasswordTrait,
        LogoutTrait, MemberDeletesAccountTrait, MemberLoginsWithPasswordTrait,
        MemberRegistersWithPasswordTrait, MemberVerifiesEmailTrait,
    },
    user_account_rest_provide,
};

use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;

pub async fn user_account_infrastructure_provider<I, L>(
    container: &mut Container,
    connection_url: impl Into<String>,
    max_db_connections: u32,
    member_jwt_token_secret: impl Into<String>,
    member_jwt_token_ttl: i64,
    guest_jwt_token_secret: impl Into<String>,
    guest_jwt_token_ttl: i64,
) -> Result<(), DiError>
where
    I: Id + 'static,
    L: LoggerTrait + 'static,
{
    user_account_rest_provide::<I>(container, "/api/v1");

    let connection_url = connection_url.into();
    let member_jwt_token_secret = member_jwt_token_secret.into();
    let member_token_generator = Arc::new(JwtTokenGenerator::try_new(
        &member_jwt_token_secret,
        member_jwt_token_ttl,
    )?);
    let guest_jwt_token_secret = guest_jwt_token_secret.into();
    let guest_token_generator = Arc::new(JwtTokenGenerator::try_new(
        &guest_jwt_token_secret,
        guest_jwt_token_ttl,
    )?);
    let pool = PgPoolOptions::new()
        .max_connections(max_db_connections)
        .min_connections(2)
        .connect(&connection_url)
        .await
        .map_err(anyhow::Error::from)?;

    container.provide_factory::<UserAccountSqlxPostgresAdapter<L>, _>(move |c| {
        let logger = c.resolve::<L>()?;

        Ok(Arc::new(UserAccountSqlxPostgresAdapter(
            SqlxPostgresAdapter::new(pool.clone(), logger),
        )))
    });

    container.provide_factory::<dyn PasswordCredentialRepositoryTrait<Id = UniqueId>, _>(|c| {
        let adapter = c.resolve::<UserAccountSqlxPostgresAdapter<L>>()?;
        let encryptor = c.resolve::<dyn Encryptor>()?;
        Ok(Arc::new(PasswordCredentialRepository::new(
            adapter, encryptor,
        )))
    });

    container.provide_factory::<dyn RestorePasswordTokenRepositoryTrait<Id = UniqueId>, _>(|c| {
        let adapter = c.resolve::<UserAccountSqlxPostgresAdapter<L>>()?;
        Ok(Arc::new(RestorePasswordTokenRepository::new(adapter)))
    });

    container.provide_factory::<dyn EmailConfirmationTokenRepositoryTrait<Id = UniqueId>, _>(|c| {
        let adapter = c.resolve::<UserAccountSqlxPostgresAdapter<L>>()?;
        Ok(Arc::new(EmailConfirmationTokenRepository::new(adapter)))
    });

    container.provide_factory::<dyn GuestGeneratorTrait<Id = UniqueId>, _>(move |_c| {
        Ok(guest_token_generator.clone())
    });

    container.provide_factory::<dyn MemberGeneratorTrait<Id = UniqueId>, _>(move |_c| {
        Ok(member_token_generator.clone())
    });

    container.provide_factory::<dyn LogoutTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<MemberLogsOutUc<UniqueId>>()?;
        let cookie_service = c.resolve::<CookieService>()?;
        Ok(Arc::new(LogoutHandler::new(uc, cookie_service)))
    });

    container.provide_factory::<dyn GuestRegistersTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<GuestRegistersUc<UniqueId>>()?;
        let cookie_service = c.resolve::<CookieService>()?;
        Ok(Arc::new(GuestRegistersHandler::new(uc, cookie_service)))
    });

    container.provide_factory::<dyn GuestRequestsRestoreTokenTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<GuestRequestsRestoreTokenUc<UniqueId, L>>()?;
        let logger = c.resolve::<L>()?;
        let transformer = Arc::new(DtoToGuestRequestsRestoreTokenParams::new());
        Ok(Arc::new(GuestRequestsRestoreTokenHandler::new(
            uc,
            logger,
            transformer,
        )))
    });

    container.provide_factory::<dyn GuestWithTokenChangesPasswordTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<GuestWithTokenChangesPasswordUc<UniqueId, L>>()?;
        let transformer = Arc::new(DtoToGuestWithTokenChangesPasswordParams::new());
        Ok(Arc::new(GuestWithTokenChangesPasswordHandler::new(
            uc,
            transformer,
        )))
    });

    container.provide_factory::<dyn MemberDeletesAccountTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<MemberDeletesAccountUc<UniqueId>>()?;
        Ok(Arc::new(MemberDeletesAccountHandler::new(uc)))
    });

    container.provide_factory::<dyn MemberLoginsWithPasswordTrait<Id = UniqueId>, _>(move |c| {
        let uc = c.resolve::<MemberLoginsWithPasswordUc<UniqueId, L>>()?;
        let transformer = Arc::new(DtoToMemberLoginsWithPasswordParams::new());
        let cookie_service = c.resolve::<CookieService>()?;
        Ok(Arc::new(MemberLoginsWithPasswordHandler::new(
            uc,
            transformer,
            member_jwt_token_ttl,
            cookie_service,
        )))
    });

    container.provide_factory::<dyn MemberRegistersWithPasswordTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<MemberRegistersWithPasswordUc<UniqueId>>()?;
        let transformer = Arc::new(DtoToMemberRegistersWithPasswordParams::new());
        Ok(Arc::new(MemberRegistersWithPasswordHandler::new(
            uc,
            transformer,
        )))
    });

    container.provide_factory::<dyn MemberVerifiesEmailTrait<Id = UniqueId>, _>(|c| {
        let uc = c.resolve::<dyn MemberConfirmsEmailUcTrait<Id = UniqueId>>()?;
        let logger = c.resolve::<L>()?;
        Ok(Arc::new(MemberVerifiesEmailHandler::new(uc, logger)))
    });
    Ok(())
}
