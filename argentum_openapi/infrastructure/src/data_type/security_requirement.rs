use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SecurityRequirementObject {
    #[serde(flatten)]
    value: BTreeMap<String, Vec<String>>,
}

impl SecurityRequirementObject {
    pub fn schemes(&self) -> impl Iterator<Item = &str> {
        self.value.keys().map(String::as_str)
    }
}
