use crate::generator::{AuthCookieNameResolver, is_optional_cookie_auth};
use crate::template::Renderer;
use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};
use convert_case::{Case, Casing};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct HandlerGenerator {
    renderer: Arc<Renderer>,
    auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
}

const MOD_PATH: &str = "/src/server/handler/mod.rs";
const MOD_TEMPLATE: &str = "server/handler.mod";
const ITEM_TEMPLATE: &str = "server/handler.item";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemData {
    operation: Operation,
    cookie_auth_names: Vec<String>,
    requires_user: bool,
}

impl HandlerGenerator {
    pub fn new(
        renderer: Arc<Renderer>,
        auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
    ) -> Self {
        Self {
            renderer,
            auth_cookie_name_resolver,
        }
    }

    fn generate_item(
        &self,
        base_output_path: &str,
        operation: &Operation,
        spec: &SpecificationRoot,
    ) -> Result<(), String> {
        let file_path = format!(
            "/src/server/handler/{}_handler.rs",
            operation.operation_id.to_case(Case::Snake)
        );

        let requires_user = operation.security.is_some() && !is_optional_cookie_auth(operation);
        let data = ItemData {
            operation: operation.clone(),
            cookie_auth_names: self.auth_cookie_name_resolver.resolve(operation, spec)?,
            requires_user,
        };

        self.renderer
            .render(base_output_path, ITEM_TEMPLATE, &data, file_path.as_str())?;

        Ok(())
    }

    fn generate_mod(
        &self,
        base_output_path: &str,
        operations: Vec<Operation>,
    ) -> Result<(), String> {
        let data = HashMap::from([("operations", operations)]);

        self.renderer
            .render(base_output_path, MOD_TEMPLATE, data, MOD_PATH)
    }

    pub fn generate(&self, base_output_path: &str, spec: &SpecificationRoot) -> Result<(), String> {
        let operations = spec.operations();
        self.generate_mod(base_output_path, operations.clone())?;

        for operation in operations.into_iter() {
            self.generate_item(base_output_path, &operation, spec)?;
        }

        Ok(())
    }
}
