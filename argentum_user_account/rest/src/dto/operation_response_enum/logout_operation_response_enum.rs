use argentum_rest_infrastructure::data_type::http_response::ContentTypeResponseTrait;
use http::StatusCode;

use crate::dto::response::LoggedOutResponse;

pub enum LogoutOperationResponseEnum {
    Status204(LoggedOutResponse),
}

impl LogoutOperationResponseEnum {
    pub fn to_status_code(&self) -> StatusCode {
        match self {
            Self::Status204(_) => {
                StatusCode::from_u16(204).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }

    pub fn to_response(&self) -> Box<dyn ContentTypeResponseTrait> {
        match self {
            Self::Status204(r) => r.to_content_type_response_trait(),
        }
    }
}
