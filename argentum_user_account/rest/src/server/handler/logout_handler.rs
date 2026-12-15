use crate::dto::operation_response_enum::LogoutOperationResponseEnum;
use crate::dto::request::LogoutRequest;
use argentum_rest_infrastructure::data_type::error::{HttpError, NotImplementedError};
use argentum_standard_business::data_type::id::Id;

use async_trait::async_trait;

#[async_trait]
pub trait LogoutTrait: Send + Sync {
    type Id: Id;

    async fn handle(&self, _req: LogoutRequest) -> Result<LogoutOperationResponseEnum, HttpError> {
        Err(HttpError::NotImplemented(NotImplementedError::new()))
    }
}
