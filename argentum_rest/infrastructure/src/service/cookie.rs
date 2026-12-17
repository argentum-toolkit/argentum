use http::{HeaderMap, HeaderValue, header::SET_COOKIE};

#[derive(Default)]
pub struct CookieService;

impl CookieService {
    pub fn new() -> Self {
        Self
    }

    pub fn set_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        name: &str,
        value: &str,
        max_age_seconds: i64,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        self.append_auth_cookie(headers, name, value, max_age_seconds)
    }

    pub fn clear_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        name: &str,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        self.append_auth_cookie(headers, name, "", 0)
    }

    fn append_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        name: &str,
        value: &str,
        max_age_seconds: i64,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        let cookie = format!(
            "{name}={value}; Path=/; Max-Age={max_age_seconds}; SameSite=Lax; HttpOnly; Secure"
        );
        headers.append(SET_COOKIE, HeaderValue::from_str(&cookie)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::CookieService;
    use http::{HeaderMap, header::SET_COOKIE};

    #[test]
    fn writes_auth_cookie_with_secure_defaults() {
        let service = CookieService::new();
        let mut headers = HeaderMap::new();

        service
            .set_auth_cookie(
                &mut headers,
                "ag_member_session_token",
                "secret-token",
                3600,
            )
            .unwrap();

        let cookie = headers.get(SET_COOKIE).unwrap().to_str().unwrap();
        assert!(cookie.starts_with("ag_member_session_token=secret-token;"));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Max-Age=3600"));
        assert!(cookie.contains("SameSite=Lax"));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("Secure"));
    }

    #[test]
    fn clears_cookie_and_keeps_repeated_set_cookie_values_separate() {
        let service = CookieService::new();
        let mut headers = HeaderMap::new();

        service
            .set_auth_cookie(&mut headers, "ag_guest_session_token", "guest-token", 3600)
            .unwrap();
        service
            .clear_auth_cookie(&mut headers, "ag_guest_session_token")
            .unwrap();

        let cookies: Vec<_> = headers
            .get_all(SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap())
            .collect();
        assert_eq!(cookies.len(), 2);
        assert!(cookies[1].starts_with("ag_guest_session_token=;"));
        assert!(cookies[1].contains("Max-Age=0"));
    }
}
