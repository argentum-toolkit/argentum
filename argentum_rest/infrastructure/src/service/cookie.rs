use http::{HeaderMap, HeaderValue, header::SET_COOKIE};

pub struct CookieService {
    prefix: String,
}

impl CookieService {
    pub const DEFAULT_PREFIX: &'static str = "ag_";

    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }

    pub fn set_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        canonical_name: &str,
        value: &str,
        max_age_seconds: i64,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        self.append_auth_cookie(headers, canonical_name, value, max_age_seconds)
    }

    pub fn clear_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        canonical_name: &str,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        self.append_auth_cookie(headers, canonical_name, "", 0)
    }

    fn append_auth_cookie(
        &self,
        headers: &mut HeaderMap,
        canonical_name: &str,
        value: &str,
        max_age_seconds: i64,
    ) -> Result<(), http::header::InvalidHeaderValue> {
        let cookie = format!(
            "{}={value}; Path=/; Max-Age={max_age_seconds}; SameSite=Lax; HttpOnly; Secure",
            self.resolve_name(canonical_name)
        );
        headers.append(SET_COOKIE, HeaderValue::from_str(&cookie)?);
        Ok(())
    }

    fn resolve_name(&self, canonical_name: &str) -> String {
        canonical_name
            .strip_prefix(Self::DEFAULT_PREFIX)
            .map(|suffix| format!("{}{suffix}", self.prefix))
            .unwrap_or_else(|| canonical_name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::CookieService;
    use http::{HeaderMap, header::SET_COOKIE};

    #[test]
    fn writes_auth_cookie_with_secure_defaults_and_configured_prefix() {
        let service = CookieService::new("gv_");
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
        assert!(cookie.starts_with("gv_member_session_token=secret-token;"));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Max-Age=3600"));
        assert!(cookie.contains("SameSite=Lax"));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("Secure"));
    }

    #[test]
    fn clears_cookie_and_keeps_repeated_set_cookie_values_separate() {
        let service = CookieService::new(CookieService::DEFAULT_PREFIX);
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
