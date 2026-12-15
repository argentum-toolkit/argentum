use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SecuritySchemeObject {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scheme: String,

    #[serde(rename = "type", default)]
    pub security_scheme_type: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,

    #[serde(rename = "in", default, skip_serializing_if = "String::is_empty")]
    pub in_location: String,

    #[serde(rename = "bearerFormat", skip_serializing_if = "Option::is_none")]
    pub bearer_format: Option<String>,

    //TODO: add field flows
    #[serde(
        rename = "openIdConnectUrl",
        default,
        skip_serializing_if = "String::is_empty"
    )]
    pub open_id_connect_url: String,
}

#[cfg(test)]
mod tests {
    use super::SecuritySchemeObject;
    use serde_json::json;

    #[test]
    fn omits_fields_that_do_not_apply_to_api_key_cookie_scheme() {
        let scheme = SecuritySchemeObject {
            scheme: String::new(),
            security_scheme_type: "apiKey".to_string(),
            description: None,
            name: "ag_member_session_token".to_string(),
            in_location: "cookie".to_string(),
            bearer_format: None,
            open_id_connect_url: String::new(),
        };

        assert_eq!(
            serde_json::to_value(scheme).unwrap(),
            json!({
                "type": "apiKey",
                "name": "ag_member_session_token",
                "in": "cookie"
            })
        );
    }

    #[test]
    fn serializes_bearer_format_with_openapi_field_name() {
        let scheme = SecuritySchemeObject {
            scheme: "bearer".to_string(),
            security_scheme_type: "http".to_string(),
            description: None,
            name: String::new(),
            in_location: String::new(),
            bearer_format: Some("JWT".to_string()),
            open_id_connect_url: String::new(),
        };

        assert_eq!(
            serde_json::to_value(scheme).unwrap(),
            json!({
                "type": "http",
                "scheme": "bearer",
                "bearerFormat": "JWT"
            })
        );
    }
}
