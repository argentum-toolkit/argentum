use std::sync::Arc;

use crate::generator::AuthCookieNameResolver;
use crate::template::Renderer;
use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};

const PATH: &str = "/src/di.rs";
const TEMPLATE: &str = "di";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    pub operations: Vec<Operation>,
    pub bearer_auth_enabled: bool,
    pub component_name: String,
}

pub(crate) struct DiGenerator {
    renderer: Arc<Renderer>,
    auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
}

impl DiGenerator {
    pub fn new(
        renderer: Arc<Renderer>,
        auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
    ) -> Self {
        Self {
            renderer,
            auth_cookie_name_resolver,
        }
    }

    pub fn generate(
        &self,
        base_output_path: &str,
        spec: &SpecificationRoot,
        component_name: &str,
    ) -> Result<(), String> {
        let operations = spec.operations();

        let mut bearer_auth_enabled = false;

        for operation in &operations {
            let cookie_auth_name = self.auth_cookie_name_resolver.resolve(operation, spec)?;
            bearer_auth_enabled |= operation.security.is_some() && cookie_auth_name.is_none();
        }

        let data = Data {
            operations,
            bearer_auth_enabled,
            component_name: component_name.to_owned(),
        };

        self.renderer
            .render(base_output_path, TEMPLATE, data, PATH)?;

        Ok(())
    }
}
