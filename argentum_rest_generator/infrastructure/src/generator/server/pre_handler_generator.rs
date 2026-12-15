use crate::generator::AuthCookieNameResolver;
use crate::template::Renderer;
use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};
use std::sync::Arc;

const PATH: &str = "/src/server/pre_handler.rs";
const TEMPLATE: &str = "server/pre_handler";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct OperationData {
    #[serde(flatten)]
    operation: Operation,
    cookie_auth_name: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    pub operations: Vec<OperationData>,
    pub bearer_auth_enabled: bool,
    pub cookie_auth_enabled: bool,
}

pub(crate) struct PreHandlerGenerator {
    renderer: Arc<Renderer>,
    auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
}

impl PreHandlerGenerator {
    pub fn new(
        renderer: Arc<Renderer>,
        auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
    ) -> Self {
        Self {
            renderer,
            auth_cookie_name_resolver,
        }
    }

    pub fn generate(&self, base_output_path: &str, spec: &SpecificationRoot) -> Result<(), String> {
        let operations = spec.operations();
        let mut bearer_auth_enabled = false;
        let mut cookie_auth_enabled = false;
        let operations = operations
            .into_iter()
            .map(|operation| {
                let cookie_auth_name = self.auth_cookie_name_resolver.resolve(&operation, spec)?;
                bearer_auth_enabled |= operation.security.is_some() && cookie_auth_name.is_none();
                cookie_auth_enabled |= cookie_auth_name.is_some();
                Ok(OperationData {
                    operation,
                    cookie_auth_name,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        let data = Data {
            operations,
            bearer_auth_enabled,
            cookie_auth_enabled,
        };

        self.renderer
            .render(base_output_path, TEMPLATE, data, PATH)?;

        Ok(())
    }
}
