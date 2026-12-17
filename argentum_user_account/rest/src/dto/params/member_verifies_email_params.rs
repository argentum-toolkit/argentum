use crate::dto::path_params::MemberVerifiesEmailPathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct MemberVerifiesEmailParams {
    pub headers: MemberVerifiesEmailHeaderParams,
    pub path: MemberVerifiesEmailPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for MemberVerifiesEmailParams {
    type Headers = MemberVerifiesEmailHeaderParams;
    type Path = MemberVerifiesEmailPathParams;
    type Query = EmptyQueryParams;

    fn new(path: Self::Path, query: Self::Query, headers: Self::Headers) -> Self {
        Self {
            path,
            query,
            headers,
        }
    }

    fn path(&self) -> &Self::Path {
        &self.path
    }

    fn query(&self) -> &Self::Query {
        &self.query
    }

    fn headers(&self) -> &Self::Headers {
        &self.headers
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct MemberVerifiesEmailHeaderParams {
    pub cookie: MemberVerifiesEmailCookie,
}

impl HttpHeaderParams for MemberVerifiesEmailHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_guest_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct MemberVerifiesEmailCookie {
    pub ag_guest_session_token: Option<String>,
}
