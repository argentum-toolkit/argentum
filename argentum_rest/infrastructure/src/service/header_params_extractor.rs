use crate::data_type::HttpHeaderParams;
use crate::service::{CookieExtractor, ValidationErrorTransformer};
use argentum_standard_business::invariant_violation::{InvariantResult, Violations};
use hyper::HeaderMap;
use serde_json::{Map, Value};
use std::sync::Arc;

pub struct HeaderParamsExtractor {
    validation_error_transformer: Arc<ValidationErrorTransformer>,
    cookie_extractor: CookieExtractor,
}

impl HeaderParamsExtractor {
    pub fn new(validation_error_transformer: Arc<ValidationErrorTransformer>) -> Self {
        Self {
            validation_error_transformer,
            cookie_extractor: CookieExtractor::new(),
        }
    }

    pub fn extract<R>(&self, headers: &HeaderMap) -> InvariantResult<R>
    where
        R: HttpHeaderParams,
    {
        let mut map = Map::new();

        for (k, v) in headers.iter() {
            let value = v.to_str().map_err(|_e| {
                Violations::new(
                    vec!["Internal server error (Wrong header value)".to_string()],
                    None,
                )
            })?;
            map.insert(k.to_string(), Value::String(value.to_string()));
        }

        if !R::COOKIE_NAMES.is_empty() {
            let cookie_map: Map<String, Value> = R::COOKIE_NAMES
                .iter()
                .filter_map(|name| {
                    self.cookie_extractor
                        .extract(headers, name)
                        .map(|value| (name.to_string(), Value::String(value)))
                })
                .collect();
            map.insert("cookie".to_string(), Value::Object(cookie_map));
        }

        let pp = serde_json::to_string(&map).map_err(|_e| {
            Violations::new(
                vec!["Internal server error (serialization)".to_string()],
                None,
            )
        })?;

        let deserialized = R::from_json_slice(pp.as_ref());

        match deserialized {
            Ok(value) => Ok(value),
            Err(e) => {
                let violations = self.validation_error_transformer.transform(e);

                Err(violations)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HeaderParamsExtractor;
    use crate::data_type::HttpHeaderParams;
    use crate::service::{PathParamsExtractor, ValidationErrorTransformer};
    use hyper::HeaderMap;
    use hyper::header::{COOKIE, HeaderValue};
    use serde::Deserialize;
    use serde_valid::Validate;
    use std::collections::HashMap;
    use std::error::Error;
    use std::sync::Arc;

    #[derive(Debug, Deserialize, Validate)]
    struct ExtractMock {
        pub title: String,
    }

    #[derive(Debug, Deserialize, Validate)]
    struct CookieCookies {
        pub ag_session: Option<String>,
    }

    #[derive(Debug, Deserialize, Validate)]
    struct CookieHeaders {
        pub cookie: CookieCookies,
    }

    impl HttpHeaderParams for CookieHeaders {
        const COOKIE_NAMES: &'static [&'static str] = &["ag_session"];
    }

    fn headers_with_cookie(value: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, HeaderValue::from_static(value));
        headers
    }

    #[test]
    fn present_cookie_is_some() {
        let extractor = HeaderParamsExtractor::new(Arc::new(ValidationErrorTransformer::new()));
        let headers = headers_with_cookie("ag_session=token");

        let result = extractor.extract::<CookieHeaders>(&headers);

        assert_eq!(
            result
                .map_err(|_| "Can't extract")
                .unwrap()
                .cookie
                .ag_session,
            Some("token".to_string())
        );
    }

    #[test]
    fn absent_cookie_is_none_not_error() {
        let extractor = HeaderParamsExtractor::new(Arc::new(ValidationErrorTransformer::new()));

        let result = extractor.extract::<CookieHeaders>(&HeaderMap::new());

        assert_eq!(
            result
                .map_err(|_| "Can't extract")
                .unwrap()
                .cookie
                .ag_session,
            None
        );
    }

    #[test]
    fn cookie_header_without_named_cookie_is_not_an_error() {
        let extractor = HeaderParamsExtractor::new(Arc::new(ValidationErrorTransformer::new()));
        let headers = headers_with_cookie("other=1");

        let result = extractor.extract::<CookieHeaders>(&headers);

        assert!(result.is_ok());
    }

    #[test]
    fn test_extract() -> Result<(), Box<dyn Error>> {
        let extractor = PathParamsExtractor::new(Arc::new(ValidationErrorTransformer::new()));

        let params = HashMap::from([("title", "v")]);
        let result = extractor.extract::<ExtractMock>(params);

        assert!(result.is_ok());
        assert_eq!(result.map_err(|_| "Can't extract")?.title, "v".to_string());

        Ok(())
    }

    #[test]
    fn test_extract_with_wrong_params() {
        let extractor = PathParamsExtractor::new(Arc::new(ValidationErrorTransformer::new()));

        let params = HashMap::from([("wrong_field", "v")]);
        let result = extractor.extract::<ExtractMock>(params);

        assert!(result.is_err());
    }
}
