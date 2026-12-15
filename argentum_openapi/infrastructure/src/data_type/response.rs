use crate::data_type::{HeaderObject, MediaTypeObject, RefOrObject};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Response {
    #[serde(default)]
    pub content: BTreeMap<String, MediaTypeObject>,

    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, RefOrObject<HeaderObject>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::Response;

    #[test]
    fn parses_and_serializes_response_header_schema() {
        let response: Response = serde_json::from_str(
            r#"{"description":"created","headers":{"Set-Cookie":{"required":false,"schema":{"type":"string"}}}}"#,
        )
        .unwrap();

        assert!(response.headers.contains_key("Set-Cookie"));
        assert!(serde_json::to_value(response).unwrap()["headers"]["Set-Cookie"].is_object());
    }

    #[test]
    fn omits_empty_response_headers_when_serializing() {
        let response: Response = serde_json::from_str(r#"{"description":"created"}"#).unwrap();

        assert!(
            serde_json::to_value(response)
                .unwrap()
                .get("headers")
                .is_none()
        );
    }
}
