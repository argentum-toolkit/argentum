use argentum_rest_infrastructure::{
    data_type::error::{HttpError, InternalServerError},
    service::CookieService,
};
use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
use argentum_user_account_rest::{
    dto::{
        operation_response_enum::LogoutOperationResponseEnum, request::LogoutRequest,
        response::LoggedOutResponse,
    },
    server::handler::LogoutTrait,
};
use async_trait::async_trait;
use std::sync::Arc;

pub struct LogoutHandler {
    cookie_service: Arc<CookieService>,
}

impl LogoutHandler {
    pub fn new(cookie_service: Arc<CookieService>) -> Self {
        Self { cookie_service }
    }
}

#[async_trait]
impl LogoutTrait for LogoutHandler {
    type Id = UniqueId;

    async fn handle(&self, _req: LogoutRequest) -> Result<LogoutOperationResponseEnum, HttpError> {
        let mut response = LoggedOutResponse::new_no_content();
        for name in ["ag_guest_session_token", "ag_member_session_token"] {
            self.cookie_service
                .clear_auth_cookie(response.headers_mut(), name)
                .map_err(|error| {
                    HttpError::InternalServerError(InternalServerError::new(Arc::new(error)))
                })?;
        }

        Ok(LogoutOperationResponseEnum::Status204(response))
    }
}
