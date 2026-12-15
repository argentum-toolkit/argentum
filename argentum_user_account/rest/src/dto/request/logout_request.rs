use crate::dto::params::LogoutParams;
use argentum_rest_infrastructure::data_type::EmptyRequestBody;
use argentum_rest_infrastructure::data_type::HttpRequest;

pub struct LogoutRequest {
    pub body: EmptyRequestBody,
    pub params: LogoutParams,
}

impl HttpRequest for LogoutRequest {
    type Body = EmptyRequestBody;
    type Params = LogoutParams;

    fn new(body: EmptyRequestBody, params: LogoutParams) -> Self {
        Self { body, params }
    }

    fn body(&self) -> &Self::Body {
        &self.body
    }

    fn params(&self) -> &Self::Params {
        &self.params
    }
}
