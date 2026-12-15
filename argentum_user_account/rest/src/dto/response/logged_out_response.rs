use argentum_rest_infrastructure::data_type::http_response::ContentTypeResponseTrait;
use argentum_rest_infrastructure::data_type::http_response::NoContent;

#[derive(Clone)]
pub enum LoggedOutResponse {
    NoContent(NoContent),
}

impl LoggedOutResponse {
    pub fn new_no_content() -> Self {
        Self::NoContent(NoContent::new())
    }

    pub fn headers_mut(&mut self) -> &mut http::HeaderMap {
        match self {
            Self::NoContent(r) => r.headers_mut(),
        }
    }

    pub fn to_content_type_response_trait(&self) -> Box<dyn ContentTypeResponseTrait> {
        match self {
            Self::NoContent(r) => Box::new(r.clone()),
        }
    }
}
