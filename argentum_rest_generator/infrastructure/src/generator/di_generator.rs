use std::sync::Arc;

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
}

impl DiGenerator {
    pub fn new(renderer: Arc<Renderer>) -> Self {
        Self { renderer }
    }

    pub fn generate(
        &self,
        base_output_path: &str,
        spec: &SpecificationRoot,
        component_name: &str,
    ) -> Result<(), String> {
        let operations = spec.operations();

        let bearer_auth_enabled = operations
            .iter()
            .any(|operation| operation.security.is_some());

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
