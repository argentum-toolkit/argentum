use std::rc::Rc;

use super::Security;
use super::SecurityRepository;
use super::UserId;
use argentum_user_account_rest::client::Client;

#[derive(Clone)]
pub struct ClientSideAuthenticator {
    client: Rc<Client>,
    security_repository: Rc<SecurityRepository>,
    initialization_error: Option<String>,
}

impl ClientSideAuthenticator {
    pub fn new(client: Rc<Client>, security_repository: Rc<SecurityRepository>) -> Self {
        Self {
            client,
            security_repository,
            initialization_error: None,
        }
    }

    pub async fn init(&self) -> Result<(), String> {
        if self.security_repository.read().is_none() {
            self.create_guest_session().await?;
            self.security_repository.save(Security::Guest);
        }

        Ok(())
    }

    pub fn set_initialization_result(&mut self, result: Result<(), String>) {
        self.initialization_error = result.err();
    }

    pub fn initialization_error(&self) -> Option<&str> {
        self.initialization_error.as_deref()
    }

    async fn create_guest_session(&self) -> Result<(), String> {
        use argentum_rest_infrastructure::data_type::{
            EmptyHeaderParams, EmptyQueryParams, EmptyRequestBody, HttpParams, HttpRequest,
        };
        use argentum_user_account_rest::dto::{
            operation_response_enum::GuestRegistersOperationResponseEnum,
            params::GuestRegistersParams, path_params::GuestRegistersPathParams,
            request::GuestRegistersRequest,
        };

        let req = GuestRegistersRequest::new(
            EmptyRequestBody {},
            GuestRegistersParams::new(
                GuestRegistersPathParams::new(),
                EmptyQueryParams {},
                EmptyHeaderParams {},
            ),
        );

        match self.client.guest_registers(req).await? {
            GuestRegistersOperationResponseEnum::Status201(_) => Ok(()),
        }
    }

    pub fn auth_user(&mut self, user_id: UserId) {
        self.security_repository.save(Security::Member(user_id));
    }

    pub async fn logout(&mut self) -> Result<(), String> {
        use argentum_rest_infrastructure::data_type::{
            EmptyHeaderParams, EmptyQueryParams, EmptyRequestBody, HttpParams, HttpRequest,
        };
        use argentum_user_account_rest::dto::{
            operation_response_enum::LogoutOperationResponseEnum,
            params::{LogoutCookie, LogoutHeaderParams, LogoutParams},
            path_params::LogoutPathParams,
            request::LogoutRequest,
        };

        let req = LogoutRequest::new(
            EmptyRequestBody {},
            LogoutParams::new(
                LogoutPathParams::new(),
                EmptyQueryParams {},
                LogoutHeaderParams {
                    cookie: LogoutCookie {
                        ag_member_session_token: None,
                        ag_guest_session_token: None,
                    },
                },
            ),
        );
        match self.client.logout(req).await? {
            LogoutOperationResponseEnum::Status204(_) => {}
        }

        self.security_repository.clear();
        self.create_guest_session().await?;
        self.security_repository.save(Security::Guest);
        Ok(())
    }

    pub fn get_user(&self) -> Option<UserId> {
        match self.security_repository.read() {
            Some(Security::Member(id)) => Some(id),
            _ => None,
        }
    }
}
