use crate::dto::path_params::GuestRequestsRestoreTokenPathParams;
use argentum_rest_infrastructure::data_type::HttpHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
use serde::Deserialize;
use serde_valid::Validate;

//TODO: query params generator
pub struct GuestRequestsRestoreTokenParams {
    pub headers: GuestRequestsRestoreTokenHeaderParams,
    pub path: GuestRequestsRestoreTokenPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for GuestRequestsRestoreTokenParams {
    type Headers = GuestRequestsRestoreTokenHeaderParams;
    type Path = GuestRequestsRestoreTokenPathParams;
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
pub struct GuestRequestsRestoreTokenHeaderParams {
    pub cookie: GuestRequestsRestoreTokenCookie,
}

impl HttpHeaderParams for GuestRequestsRestoreTokenHeaderParams {
    const COOKIE_NAMES: &'static [&'static str] = &["ag_guest_session_token"];
}

#[derive(Debug, Deserialize, Validate)]
pub struct GuestRequestsRestoreTokenCookie {
    pub ag_guest_session_token: Option<String>,
}
