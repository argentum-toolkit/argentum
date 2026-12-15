use http::{HeaderMap, header::COOKIE};

#[derive(Default)]
pub struct CookieExtractor;

impl CookieExtractor {
    pub fn new() -> Self {
        Self
    }

    pub fn extract(&self, headers: &HeaderMap, name: &str) -> Option<String> {
        headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|cookie| cookie.trim().split_once('='))
            .find_map(|(cookie_name, value)| {
                (cookie_name.trim() == name).then(|| value.trim().to_string())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::CookieExtractor;
    use http::{HeaderMap, HeaderValue, header::COOKIE};

    #[test]
    fn extracts_named_cookie_from_cookie_header() {
        let mut headers = HeaderMap::new();
        headers.append(
            COOKIE,
            HeaderValue::from_static("other=ignored; session=token%3Dvalue"),
        );

        assert_eq!(
            CookieExtractor::new().extract(&headers, "session"),
            Some("token%3Dvalue".to_string())
        );
    }

    #[test]
    fn searches_all_cookie_headers_and_does_not_match_prefixes() {
        let mut headers = HeaderMap::new();
        headers.append(COOKIE, HeaderValue::from_static("session-old=wrong"));
        headers.append(COOKIE, HeaderValue::from_static("session=right"));

        assert_eq!(
            CookieExtractor::new().extract(&headers, "session"),
            Some("right".to_string())
        );
        assert_eq!(CookieExtractor::new().extract(&headers, "absent"), None);
    }
}
