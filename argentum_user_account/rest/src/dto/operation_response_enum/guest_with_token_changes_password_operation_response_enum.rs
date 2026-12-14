use argentum_rest_infrastructure::data_type::http_response::ContentTypeResponseTrait;
use http::StatusCode;

use crate::dto::response::EmptyOkResponse;
use crate::dto::response::Status400Response;
use crate::dto::response::Status401Response;
use crate::dto::response::Status422Response;

pub enum GuestWithTokenChangesPasswordOperationResponseEnum {
    Status200(EmptyOkResponse),
    Status400(Status400Response),
    Status401(Status401Response),
    Status422(Status422Response),
}

impl GuestWithTokenChangesPasswordOperationResponseEnum {
    pub fn to_status_code(&self) -> StatusCode {
        match self {
            Self::Status200(_) => {
                StatusCode::from_u16(200).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
            Self::Status400(_) => {
                StatusCode::from_u16(400).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
            Self::Status401(_) => {
                StatusCode::from_u16(401).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
            Self::Status422(_) => {
                StatusCode::from_u16(422).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }

    pub fn to_response(&self) -> Box<dyn ContentTypeResponseTrait> {
        match self {
            Self::Status200(r) => r.to_content_type_response_trait(),
            Self::Status400(r) => r.to_content_type_response_trait(),
            Self::Status401(r) => r.to_content_type_response_trait(),
            Self::Status422(r) => r.to_content_type_response_trait(),
        }
    }
}
