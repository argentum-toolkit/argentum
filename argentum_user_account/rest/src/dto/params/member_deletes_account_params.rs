use crate::dto::path_params::MemberDeletesAccountPathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct MemberDeletesAccountParams {
    pub headers: MemberDeletesAccountHeaderParams,
    pub path: MemberDeletesAccountPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for MemberDeletesAccountParams {
    type Headers = MemberDeletesAccountHeaderParams;
    type Path = MemberDeletesAccountPathParams;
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
pub struct MemberDeletesAccountHeaderParams {
    pub cookie: MemberDeletesAccountCookie,
}

impl HttpHeaderParams for MemberDeletesAccountHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_member_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct MemberDeletesAccountCookie {
    pub ag_member_session_token: Option<String>,
}
