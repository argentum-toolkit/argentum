use crate::generator::AuthCookieNameResolver;
use crate::template::Renderer;
use argentum_openapi_infrastructure::data_type::{Operation, SpecificationRoot};
use convert_case::{Case, Casing};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct ParamsGenerator {
    renderer: Arc<Renderer>,
    auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
}

const MOD_PATH: &str = "/src/dto/params/mod.rs";
const MOD_TEMPLATE: &str = "dto/params.mod";
const ITEM_TEMPLATE: &str = "dto/params.item";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OperationData<'a> {
    operation: &'a Operation,
    cookie_auth_names: Vec<String>,
}

impl ParamsGenerator {
    pub fn new(
        renderer: Arc<Renderer>,
        auth_cookie_name_resolver: Arc<AuthCookieNameResolver>,
    ) -> Self {
        Self {
            renderer,
            auth_cookie_name_resolver,
        }
    }

    fn operation_data<'a>(
        &self,
        operation: &'a Operation,
        spec: &SpecificationRoot,
    ) -> Result<OperationData<'a>, String> {
        Ok(OperationData {
            operation,
            cookie_auth_names: self.auth_cookie_name_resolver.resolve(operation, spec)?,
        })
    }

    fn generate_item(&self, base_output_path: &str, data: &OperationData) -> Result<(), String> {
        let file_path = format!(
            "/src/dto/params/{}_params.rs",
            data.operation.operation_id.to_case(Case::Snake)
        );

        self.renderer
            .render(base_output_path, ITEM_TEMPLATE, data, file_path.as_str())?;

        Ok(())
    }

    fn generate_mod(
        &self,
        base_output_path: &str,
        operations: &[OperationData],
    ) -> Result<(), String> {
        let data = HashMap::from([("operations", operations)]);

        self.renderer
            .render(base_output_path, MOD_TEMPLATE, data, MOD_PATH)
    }

    pub fn generate(&self, base_output_path: &str, spec: &SpecificationRoot) -> Result<(), String> {
        let operations = spec.operations();
        let data = operations
            .iter()
            .map(|operation| self.operation_data(operation, spec))
            .collect::<Result<Vec<_>, String>>()?;

        self.generate_mod(base_output_path, &data)?;

        for operation in data.iter() {
            self.generate_item(base_output_path, operation)?;
        }

        Ok(())
    }
}
