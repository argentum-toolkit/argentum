use crate::dto::path_params::LogoutPathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct LogoutParams {
    pub headers: LogoutHeaderParams,
    pub path: LogoutPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for LogoutParams {
    type Headers = LogoutHeaderParams;
    type Path = LogoutPathParams;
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
pub struct LogoutHeaderParams {
    pub cookie: LogoutCookie,
}

impl HttpHeaderParams for LogoutHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] =
        &["ag_member_session_token", "ag_guest_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct LogoutCookie {
    pub ag_member_session_token: Option<String>,
    pub ag_guest_session_token: Option<String>,
}
