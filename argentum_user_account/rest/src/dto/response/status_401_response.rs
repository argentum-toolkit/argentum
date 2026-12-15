use argentum_rest_infrastructure::data_type::SerializableBody;
use argentum_rest_infrastructure::data_type::http_response::ContentTypeResponseTrait;

use crate::dto::schema::ProblemDetail;

#[derive(Clone)]
pub struct ApplicationProblemJson(pub ProblemDetail, pub http::HeaderMap);

impl ContentTypeResponseTrait for ApplicationProblemJson {
    fn content_type(&self) -> Option<String> {
        Some("application/problem+json".to_string())
    }

    fn body(&self) -> Box<dyn SerializableBody> {
        Box::new(self.0.clone())
    }

    fn headers(&self) -> http::HeaderMap {
        self.1.clone()
    }
}

#[derive(Clone)]
pub enum Status401Response {
    ApplicationProblemJson(ApplicationProblemJson),
}

impl Status401Response {
    pub fn new_application_problem_json(r: ProblemDetail) -> Self {
        Self::ApplicationProblemJson(ApplicationProblemJson(r, http::HeaderMap::new()))
    }

    pub fn headers_mut(&mut self) -> &mut http::HeaderMap {
        match self {
            Self::ApplicationProblemJson(r) => &mut r.1,
        }
    }

    pub fn to_content_type_response_trait(&self) -> Box<dyn ContentTypeResponseTrait> {
        match self {
            Self::ApplicationProblemJson(r) => Box::new(r.clone()),
        }
    }
}
