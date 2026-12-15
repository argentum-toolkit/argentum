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
    ) -> Result<Vec<String>, String> {
        let Some(requirements) = &operation.security else {
            return Ok(Vec::new());
        };

        let mut cookie_names = Vec::new();
        for requirement in requirements {
            let scheme_names: Vec<_> = requirement.schemes().collect();
            if scheme_names.len() != 1 {
                return Err(format!(
                    "Operation `{}` has a combined security requirement; cookie authentication only supports one scheme per alternative",
                    operation.operation_id
                ));
            }
            let scheme = spec.components.security_schemes.get(scheme_names[0]);
            let Some(scheme) = scheme.filter(|scheme| {
                scheme.security_scheme_type == "apiKey" && scheme.in_location == "cookie"
            }) else {
                if requirements.iter().any(|alternative| {
                    alternative.schemes().any(|name| {
                        spec.components
                            .security_schemes
                            .get(name)
                            .is_some_and(|scheme| {
                                scheme.security_scheme_type == "apiKey"
                                    && scheme.in_location == "cookie"
                            })
                    })
                }) {
                    return Err(format!(
                        "Operation `{}` mixes cookie auth and non-cookie auth alternatives",
                        operation.operation_id
                    ));
                }
                return Ok(Vec::new());
            };

            let name = self.resolve_name(&scheme.name);
            if name.is_empty() {
                return Err(format!(
                    "Cookie apiKey security scheme for operation `{}` must declare a non-empty name",
                    operation.operation_id
                ));
            }
            if !cookie_names.contains(&name) {
                cookie_names.push(name);
            }
        }

        cookie_names.sort_by_key(|name| !name.ends_with("member_session_token"));

        Ok(cookie_names)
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
            vec!["session-id".to_string()]
        );
    }

    #[test]
    fn replaces_default_prefix_in_cookie_name_and_generated_spec() {
        let spec = spec_with_security("[{sessionCookie: []}]", "ag_member_session_token");
        let operation = spec.operations().remove(0);
        let resolver = AuthCookieNameResolver::new("preffix_");

        assert_eq!(
            resolver.resolve(&operation, &spec).unwrap(),
            vec!["preffix_member_session_token".to_string()]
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
    fn accepts_cookie_alternatives_for_or_authentication() {
        let spec: SpecificationRoot = serde_yaml_ng::from_str(
            "openapi: 3.0.0\ninfo: {title: test, version: '1'}\npaths:\n  /test:\n    get:\n      operationId: Test\n      security: [{guest: []}, {member: []}]\n      responses: {}\ncomponents:\n  securitySchemes:\n    guest: {type: apiKey, in: cookie, name: ag_guest_session_token}\n    member: {type: apiKey, in: cookie, name: ag_member_session_token}\n",
        )
        .unwrap();
        let operation = spec.operations().remove(0);
        assert_eq!(
            AuthCookieNameResolver::new("ag_")
                .resolve(&operation, &spec)
                .unwrap(),
            vec!["ag_member_session_token", "ag_guest_session_token"]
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
