use async_trait::async_trait;
use http::{HeaderMap, StatusCode};
use serde::Serialize;

#[async_trait]
pub trait SerializableBody: erased_serde::Serialize {}
erased_serde::serialize_trait_object!(SerializableBody);

pub trait ContentTypeResponseTrait {
    fn content_type(&self) -> Option<String>;
    fn body(&self) -> Box<dyn SerializableBody>;

    fn headers(&self) -> HeaderMap {
        HeaderMap::new()
    }
}

#[derive(Clone, Default)]
pub struct NoContent {
    headers: HeaderMap,
}

impl ContentTypeResponseTrait for NoContent {
    fn content_type(&self) -> Option<String> {
        None
    }

    fn body(&self) -> Box<dyn SerializableBody> {
        EmptyBody::new_boxed()
    }

    fn headers(&self) -> HeaderMap {
        self.headers.clone()
    }
}

impl NoContent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_boxed() -> Box<Self> {
        Box::new(Self::new())
    }

    pub fn headers_mut(&mut self) -> &mut HeaderMap {
        &mut self.headers
    }
}

// #[derive(Serialize)]
pub struct HttpResponse {
    pub code: StatusCode,
    pub body: Box<dyn SerializableBody>,
    pub headers: HeaderMap,
}

impl HttpResponse {
    pub fn new(code: StatusCode, body: Box<dyn SerializableBody>) -> Self {
        HttpResponse {
            code,
            body,
            headers: HeaderMap::new(),
        }
    }

    pub fn with_headers(mut self, headers: HeaderMap) -> Self {
        self.headers = headers;
        self
    }
}

//TODO: use one body for response and for request
#[derive(Debug, Serialize)]
pub struct EmptyBody {}

#[async_trait]
impl SerializableBody for EmptyBody {}

impl EmptyBody {
    pub fn new_boxed() -> Box<EmptyBody> {
        Box::new(EmptyBody {})
    }
}

#[cfg(test)]
mod tests {
    use http::{HeaderValue, StatusCode, header::SET_COOKIE};

    use crate::data_type::http_response::{ContentTypeResponseTrait, NoContent};
    use crate::data_type::{EmptyBody, HttpResponse};

    #[test]
    fn test_constructor() {
        let teapot_response = HttpResponse::new(StatusCode::IM_A_TEAPOT, EmptyBody::new_boxed());
        assert_eq!(StatusCode::IM_A_TEAPOT, teapot_response.code);

        let ok_response = HttpResponse::new(StatusCode::OK, EmptyBody::new_boxed());
        assert_eq!(StatusCode::OK, ok_response.code);
    }

    #[test]
    fn no_content_starts_without_headers_and_accepts_multiple_values() {
        let mut response = NoContent::new();
        assert!(response.headers().is_empty());

        response
            .headers_mut()
            .append(SET_COOKIE, HeaderValue::from_static("first=value"));
        response
            .headers_mut()
            .append(SET_COOKIE, HeaderValue::from_static("second=value"));

        assert_eq!(response.headers().get_all(SET_COOKIE).iter().count(), 2);
    }
}
