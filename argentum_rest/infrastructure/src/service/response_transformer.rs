use crate::data_type::{HttpResponse, Response};
use bytes::Bytes;
use http_body_util::Full;

trait ResponseBuilderHeadersExt {
    fn headers(self, headers: http::HeaderMap) -> Self;
}

impl ResponseBuilderHeadersExt for hyper::http::response::Builder {
    fn headers(mut self, headers: http::HeaderMap) -> Self {
        if let Some(response_headers) = self.headers_mut() {
            for name in headers.keys() {
                for value in headers.get_all(name).iter() {
                    response_headers.append(name.clone(), value.clone());
                }
            }
        }

        self
    }
}

#[derive(Default)]
pub struct ResponseToJsonTransformer {}

impl ResponseToJsonTransformer {
    pub fn new() -> Self {
        Self {}
    }

    pub fn transform(&self, response: HttpResponse) -> Result<Response, String> {
        let body = serde_json::to_vec_pretty(&response.body)
            .map_err(|e| format!("Can't serialize response body. Error: {e}"))?;

        let body = Full::new(Bytes::from(body));

        hyper::Response::builder()
            .status(response.code)
            .header(hyper::header::CONTENT_TYPE, "application/json")
            .headers(response.headers)
            .body(body)
            .map_err(|e| format!("Can't build response body. Err: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use crate::data_type::{EmptyBody, HttpResponse};
    use crate::service::ResponseToJsonTransformer;

    #[test]
    fn test_transform() {
        let transformer = ResponseToJsonTransformer::new();

        let response = HttpResponse::new(StatusCode::CREATED, EmptyBody::new_boxed());

        let hyper_response = transformer
            .transform(response)
            .expect("should be able to transform response");

        assert_eq!(hyper_response.status().as_u16(), StatusCode::CREATED);
        assert_eq!(
            hyper_response
                .headers()
                .get(hyper::header::CONTENT_TYPE)
                .expect("Content-Type header is not found"),
            "application/json"
        );
    }

    #[test]
    fn preserves_multiple_set_cookie_headers() {
        let transformer = ResponseToJsonTransformer::new();
        let mut headers = http::HeaderMap::new();
        headers.append(
            http::header::SET_COOKIE,
            http::HeaderValue::from_static("first=value; Path=/"),
        );
        headers.append(
            http::header::SET_COOKIE,
            http::HeaderValue::from_static("second=value; Path=/"),
        );

        let response =
            HttpResponse::new(StatusCode::OK, EmptyBody::new_boxed()).with_headers(headers);
        let hyper_response = transformer.transform(response).unwrap();
        let set_cookies: Vec<_> = hyper_response
            .headers()
            .get_all(http::header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap())
            .collect();

        assert_eq!(set_cookies, ["first=value; Path=/", "second=value; Path=/"]);
    }
}
