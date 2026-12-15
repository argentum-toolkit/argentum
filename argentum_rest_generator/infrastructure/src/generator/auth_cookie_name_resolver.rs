use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};

pub(crate) struct AuthCookieNameResolver {
    prefix: String,
}

impl AuthCookieNameResolver {
    pub(crate) const DEFAULT_PREFIX: &'static str = "ag_";

    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }

    pub(crate) fn resolve_spec(&self, spec: &SpecificationRoot) -> SpecificationRoot {
        let mut spec = spec.clone();

        for scheme in spec.components.security_schemes.values_mut() {
            if scheme.security_scheme_type == "apiKey" && scheme.in_location == "cookie" {
                scheme.name = self.resolve_name(&scheme.name);
            }
        }

        spec
    }

    fn resolve_name(&self, name: &str) -> String {
        name.strip_prefix(Self::DEFAULT_PREFIX)
            .map(|suffix| format!("{}{suffix}", self.prefix))
            .unwrap_or_else(|| name.to_string())
    }

    pub fn resolve(
        &self,
        operation: &Operation,
        spec: &SpecificationRoot,
    ) -> Result<Option<String>, String> {
        let Some(requirements) = &operation.security else {
            return Ok(None);
        };

        let mut cookie_names = Vec::new();
        for requirement in requirements {
            for scheme_name in requirement.schemes() {
                if let Some(scheme) = spec.components.security_schemes.get(scheme_name)
                    && scheme.security_scheme_type == "apiKey"
                    && scheme.in_location == "cookie"
                {
                    cookie_names.push((
                        requirement.schemes().count(),
                        self.resolve_name(&scheme.name),
                    ));
                }
            }
        }

        if cookie_names.is_empty() {
            return Ok(None);
        }
        if requirements.len() != 1 || cookie_names.len() != 1 || cookie_names[0].0 != 1 {
            return Err(format!(
                "Operation `{}` uses cookie apiKey security in a combined security requirement; only one cookie apiKey scheme per operation is supported",
                operation.operation_id
            ));
        }

        let name = cookie_names.remove(0).1;
        if name.is_empty() {
            return Err(format!(
                "Cookie apiKey security scheme for operation `{}` must declare a non-empty name",
                operation.operation_id
            ));
        }

        Ok(Some(name))
    }
}

#[cfg(test)]
mod tests {
    use super::AuthCookieNameResolver;
    use argentum_openapi_infrastructure::data_type::SpecificationRoot;

    fn spec_with_security(security: &str, cookie_name: &str) -> SpecificationRoot {
        serde_yaml_ng::from_str(&format!(
            "openapi: 3.0.0\ninfo: {{title: test, version: '1'}}\npaths:\n  /test:\n    get:\n      operationId: Test\n      security: {security}\n      responses: {{}}\ncomponents:\n  securitySchemes:\n    sessionCookie:\n      type: apiKey\n      in: cookie\n      name: {cookie_name}\n"
        ))
        .unwrap()
    }

    #[test]
    fn finds_cookie_api_key_name_for_operation() {
        let spec = spec_with_security("[{sessionCookie: []}]", "session-id");
        let operation = spec.operations().remove(0);

        assert_eq!(
            AuthCookieNameResolver::new("ag_")
                .resolve(&operation, &spec)
                .unwrap(),
            Some("session-id".to_string())
        );
    }

    #[test]
    fn replaces_default_prefix_in_cookie_name_and_generated_spec() {
        let spec = spec_with_security("[{sessionCookie: []}]", "ag_member_session_token");
        let operation = spec.operations().remove(0);
        let resolver = AuthCookieNameResolver::new("preffix_");

        assert_eq!(
            resolver.resolve(&operation, &spec).unwrap(),
            Some("preffix_member_session_token".to_string())
        );

        let generated_spec = resolver.resolve_spec(&spec);
        assert_eq!(
            generated_spec.components.security_schemes["sessionCookie"].name,
            "preffix_member_session_token"
        );
        assert_eq!(
            spec.components.security_schemes["sessionCookie"].name,
            "ag_member_session_token"
        );
    }

    #[test]
    fn rejects_cookie_api_key_combined_with_other_security_schemes() {
        let spec = spec_with_security("[{sessionCookie: [], other: []}]", "session-id");
        let operation = spec.operations().remove(0);

        assert!(
            AuthCookieNameResolver::new("ag_")
                .resolve(&operation, &spec)
                .is_err()
        );
    }
}
