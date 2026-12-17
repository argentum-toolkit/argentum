use crate::dto::path_params::MemberSendsMessagePathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct MemberSendsMessageParams {
    pub headers: MemberSendsMessageHeaderParams,
    pub path: MemberSendsMessagePathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for MemberSendsMessageParams {
    type Headers = MemberSendsMessageHeaderParams;
    type Path = MemberSendsMessagePathParams;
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
pub struct MemberSendsMessageHeaderParams {
    pub cookie: MemberSendsMessageCookie,
}

impl HttpHeaderParams for MemberSendsMessageHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_member_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct MemberSendsMessageCookie {
    pub ag_member_session_token: Option<String>,
}
