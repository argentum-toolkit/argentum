use argentum_rest_infrastructure::data_type::SerializableBody;
use argentum_rest_infrastructure::data_type::http_response::ContentTypeResponseTrait;

use crate::dto::schema::RegistrationWithPasswordResult;

#[derive(Clone)]
pub struct ApplicationJson(pub RegistrationWithPasswordResult, pub http::HeaderMap);

impl ContentTypeResponseTrait for ApplicationJson {
    fn content_type(&self) -> Option<String> {
        Some("application/json".to_string())
    }

    fn body(&self) -> Box<dyn SerializableBody> {
        Box::new(self.0.clone())
    }

    fn headers(&self) -> http::HeaderMap {
        self.1.clone()
    }
}

#[derive(Clone)]
pub enum MemberRegisteredSuccessfullyResponse {
    ApplicationJson(ApplicationJson),
}

impl MemberRegisteredSuccessfullyResponse {
    pub fn new_application_json(r: RegistrationWithPasswordResult) -> Self {
        Self::ApplicationJson(ApplicationJson(r, http::HeaderMap::new()))
    }

    pub fn headers_mut(&mut self) -> &mut http::HeaderMap {
        match self {
            Self::ApplicationJson(r) => &mut r.1,
        }
    }

    pub fn to_content_type_response_trait(&self) -> Box<dyn ContentTypeResponseTrait> {
        match self {
            Self::ApplicationJson(r) => Box::new(r.clone()),
        }
    }
}
