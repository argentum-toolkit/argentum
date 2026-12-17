use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};

pub(crate) fn is_optional_cookie_auth(operation: &Operation) -> bool {
    operation.security.as_ref().is_some_and(|requirements| {
        requirements
            .iter()
            .any(|requirement| requirement.schemes().next().is_none())
    })
}

#[derive(Default)]
pub(crate) struct AuthCookieNameResolver;

impl AuthCookieNameResolver {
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
            if scheme_names.is_empty() {
                continue;
            }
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

            if scheme.name.is_empty() {
                return Err(format!(
                    "Cookie apiKey security scheme for operation `{}` must declare a non-empty name",
                    operation.operation_id
                ));
            }
            if !cookie_names.contains(&scheme.name) {
                cookie_names.push(scheme.name.clone());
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
            AuthCookieNameResolver.resolve(&operation, &spec).unwrap(),
            vec!["session-id".to_string()]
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
            AuthCookieNameResolver.resolve(&operation, &spec).unwrap(),
            vec!["ag_member_session_token", "ag_guest_session_token"]
        );
    }

    #[test]
    fn rejects_cookie_api_key_combined_with_other_security_schemes() {
        let spec = spec_with_security("[{sessionCookie: [], other: []}]", "session-id");
        let operation = spec.operations().remove(0);

        assert!(AuthCookieNameResolver.resolve(&operation, &spec).is_err());
    }
}
