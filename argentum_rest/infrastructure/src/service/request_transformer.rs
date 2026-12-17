use crate::data_type::error::HttpError::BadRequest;
use crate::data_type::error::{BadRequestError, HttpError};
use crate::data_type::{HttpParams, HttpRequest, RequestTrait};
use crate::service::{
    HeaderParamsExtractor, PathParamsExtractor, QueryParamsExtractor, RawPathParams,
    RawQueryParams, SchemaExtractor,
};
use argentum_standard_business::invariant_violation::{InvariantResult, Violations};
use std::sync::Arc;

pub struct RequestTransformer {
    schema_extractor: Arc<SchemaExtractor>,
    header_params_extractor: Arc<HeaderParamsExtractor>,
    path_params_extractor: Arc<PathParamsExtractor>,
    query_params_extractor: Arc<QueryParamsExtractor>,
}

impl RequestTransformer {
    pub fn new(
        schema_extractor: Arc<SchemaExtractor>,
        header_params_extractor: Arc<HeaderParamsExtractor>,
        path_params_extractor: Arc<PathParamsExtractor>,
        query_params_extractor: Arc<QueryParamsExtractor>,
    ) -> Self {
        Self {
            schema_extractor,
            header_params_extractor,
            path_params_extractor,
            query_params_extractor,
        }
    }

    pub async fn transform<R>(
        &self,
        request: impl RequestTrait,
        raw_path_params: RawPathParams<'_>,
        raw_query_params: RawQueryParams,
    ) -> Result<R, HttpError>
    where
        R: HttpRequest,
    {
        let header_result = self
            .header_params_extractor
            .extract::<<<R as HttpRequest>::Params as HttpParams>::Headers>(
            request.get_headers(),
        );

        let (header_params, header_violations) = match header_result {
            Ok(p) => (Some(p), Violations::new(vec![], None)),
            Err(e) => (None, e),
        };

        //TODO: make pretty errors
        let body_res: InvariantResult<R::Body> = self.schema_extractor.extract(request).await;

        let (body, body_violations) = match body_res {
            Ok(b) => (Some(b), Violations::new(vec![], None)),
            Err(e) => (None, e),
        };

        let path_result =
            self.path_params_extractor
                .extract::<<<R as HttpRequest>::Params as HttpParams>::Path>(raw_path_params);

        let (path_params, path_violations) = match path_result {
            Ok(p) => (Some(p), Violations::new(vec![], None)),
            Err(e) => (None, e),
        };

        let query_result =
            self.query_params_extractor
                .extract::<<<R as HttpRequest>::Params as HttpParams>::Query>(raw_query_params);

        let (query_params, query_violations) = match query_result {
            Ok(p) => (Some(p), Violations::new(vec![], None)),
            Err(e) => (None, e),
        };

        if let (Some(b), Some(pp), Some(hp), Some(qp)) =
            (body, path_params, header_params, query_params)
        {
            Ok(R::new(b, R::Params::new(pp, qp, hp)))
        } else {
            Err(BadRequest(BadRequestError::new(
                body_violations,
                path_violations,
                query_violations,
                header_violations,
            )))
        }
    }
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::RequestTransformer;
    use crate::data_type::{
        EmptyRequestBody, HttpHeaderParams, HttpParams, HttpPathParams, HttpQueryParams,
        HttpRequest, RequestTrait,
    };
    use crate::service::{
        HeaderParamsExtractor, PathParamsExtractor, QueryParamsExtractor, SchemaExtractor,
        ValidationErrorTransformer,
    };
    use async_trait::async_trait;
    use hyper::header::{COOKIE, HeaderValue};
    use hyper::{Error, HeaderMap, Method};
    use serde::Deserialize;
    use serde_valid::Validate;
    use std::collections::HashMap;
    use std::sync::Arc;

    #[derive(Debug, Deserialize, Validate)]
    struct Cookies {
        pub ag_session: Option<String>,
    }

    #[derive(Debug, Deserialize, Validate)]
    struct SessionHeaders {
        pub cookie: Cookies,
    }

    impl HttpHeaderParams for SessionHeaders {
        const COOKIE_NAMES: &'static [&'static str] = &["ag_session"];
    }

    #[derive(Debug, Deserialize, Validate)]
    struct NoPath {}

    impl HttpPathParams for NoPath {}

    #[derive(Debug, Deserialize, Validate)]
    struct NoQuery {}

    impl HttpQueryParams for NoQuery {}

    struct SessionParams {
        headers: SessionHeaders,
        path: NoPath,
        query: NoQuery,
    }

    impl HttpParams for SessionParams {
        type Headers = SessionHeaders;
        type Path = NoPath;
        type Query = NoQuery;

        fn new(path: NoPath, query: NoQuery, headers: SessionHeaders) -> Self {
            Self {
                headers,
                path,
                query,
            }
        }

        fn path(&self) -> &NoPath {
            &self.path
        }

        fn query(&self) -> &NoQuery {
            &self.query
        }

        fn headers(&self) -> &SessionHeaders {
            &self.headers
        }
    }

    struct SessionRequest {
        body: EmptyRequestBody,
        params: SessionParams,
    }

    impl HttpRequest for SessionRequest {
        type Body = EmptyRequestBody;
        type Params = SessionParams;

        fn new(body: EmptyRequestBody, params: SessionParams) -> Self {
            Self { body, params }
        }

        fn body(&self) -> &EmptyRequestBody {
            &self.body
        }

        fn params(&self) -> &SessionParams {
            &self.params
        }
    }

    struct RawRequest {
        headers: HeaderMap,
    }

    #[async_trait]
    impl RequestTrait for RawRequest {
        async fn fetch_body(self) -> Result<Vec<u8>, Error> {
            Ok(vec![])
        }

        fn method(&self) -> &Method {
            &Method::POST
        }

        fn get_headers(&self) -> &HeaderMap {
            &self.headers
        }
    }

    fn transformer() -> RequestTransformer {
        let validation = Arc::new(ValidationErrorTransformer::new());
        RequestTransformer::new(
            Arc::new(SchemaExtractor::new()),
            Arc::new(HeaderParamsExtractor::new(validation.clone())),
            Arc::new(PathParamsExtractor::new(validation.clone())),
            Arc::new(QueryParamsExtractor::new(validation)),
        )
    }

    fn request_with_cookie(cookie: &'static str) -> RawRequest {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, HeaderValue::from_static(cookie));
        RawRequest { headers }
    }

    #[tokio::test]
    async fn present_cookie_is_passed_to_typed_params() {
        let result: Result<SessionRequest, _> = transformer()
            .transform(
                request_with_cookie("ag_session=token"),
                HashMap::new(),
                HashMap::new(),
            )
            .await;

        let Ok(req) = result else {
            panic!("request with the cookie should transform");
        };
        assert_eq!(
            req.params.headers.cookie.ag_session,
            Some("token".to_string())
        );
    }

    #[tokio::test]
    async fn absent_cookie_is_none_and_not_a_bad_request() {
        let result: Result<SessionRequest, _> = transformer()
            .transform(
                request_with_cookie("other=1"),
                HashMap::new(),
                HashMap::new(),
            )
            .await;

        let Ok(req) = result else {
            panic!("a missing cookie must not be a 400");
        };
        assert_eq!(req.params.headers.cookie.ag_session, None);
    }
}
