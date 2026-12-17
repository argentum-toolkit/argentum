use crate::dto::path_params::ExchangeCodePathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct ExchangeCodeParams {
    pub headers: ExchangeCodeHeaderParams,
    pub path: ExchangeCodePathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for ExchangeCodeParams {
    type Headers = ExchangeCodeHeaderParams;
    type Path = ExchangeCodePathParams;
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
pub struct ExchangeCodeHeaderParams {
    pub cookie: ExchangeCodeCookie,
}

impl HttpHeaderParams for ExchangeCodeHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_guest_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct ExchangeCodeCookie {
    pub ag_guest_session_token: Option<String>,
}
