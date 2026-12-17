use crate::dto::path_params::MemberRegistersWithPasswordPathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct MemberRegistersWithPasswordParams {
    pub headers: MemberRegistersWithPasswordHeaderParams,
    pub path: MemberRegistersWithPasswordPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for MemberRegistersWithPasswordParams {
    type Headers = MemberRegistersWithPasswordHeaderParams;
    type Path = MemberRegistersWithPasswordPathParams;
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
pub struct MemberRegistersWithPasswordHeaderParams {
    pub cookie: MemberRegistersWithPasswordCookie,
}

impl HttpHeaderParams for MemberRegistersWithPasswordHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_guest_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct MemberRegistersWithPasswordCookie {
    pub ag_guest_session_token: Option<String>,
}
