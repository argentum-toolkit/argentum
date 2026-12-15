use crate::dto::path_params::MemberDeletesAccountPathParams;
use argentum_rest_infrastructure::data_type::EmptyHeaderParams;
use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};

//TODO: query params generator
pub struct MemberDeletesAccountParams {
    pub headers: EmptyHeaderParams,
    pub path: MemberDeletesAccountPathParams,
    pub query: EmptyQueryParams,
}

impl HttpParams for MemberDeletesAccountParams {
    type Headers = EmptyHeaderParams;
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
