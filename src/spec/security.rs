//! [`SecurityScheme`] and [`SecurityRequirement`].

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Scheme names to the scopes needed, `{"bearer": []}`.
pub type SecurityRequirement = BTreeMap<String, Vec<String>>;

/// How a client proves who it is.
///
/// The constructors cover what `toxi-auth` checks: a JWT in
/// `Authorization: Bearer`, and an API key in `X-API-Key`.
///
/// ```rust
/// use toxi_openapi::SecurityScheme;
///
/// let json = serde_json::to_value(SecurityScheme::bearer_jwt()).unwrap();
/// assert_eq!(json["type"], "http");
/// assert_eq!(json["scheme"], "bearer");
/// assert_eq!(json["bearerFormat"], "JWT");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecurityScheme {
    /// `http`, `apiKey`, `oauth2`, `openIdConnect` or `mutualTLS`.
    #[serde(rename = "type")]
    pub kind: String,
    /// What it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// For `http`: `bearer`, `basic`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    /// For `http` bearer: a hint, `JWT`.
    #[serde(rename = "bearerFormat", default, skip_serializing_if = "Option::is_none")]
    pub bearer_format: Option<String>,
    /// For `apiKey`: the header, query or cookie name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// For `apiKey`: `header`, `query` or `cookie`.
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// For `openIdConnect`: the discovery URL.
    #[serde(rename = "openIdConnectUrl", default, skip_serializing_if = "Option::is_none")]
    pub open_id_connect_url: Option<String>,
    /// For `oauth2`: the flows object, as JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flows: Option<serde_json::Value>,
}

impl SecurityScheme {
    fn of(kind: &str) -> Self {
        Self {
            kind: kind.to_string(),
            description: None,
            scheme: None,
            bearer_format: None,
            name: None,
            location: None,
            open_id_connect_url: None,
            flows: None,
        }
    }

    /// `Authorization: Bearer <jwt>`.
    pub fn bearer_jwt() -> Self {
        Self {
            scheme: Some("bearer".into()),
            bearer_format: Some("JWT".into()),
            ..Self::of("http")
        }
    }

    /// `Authorization: Basic`.
    pub fn basic() -> Self {
        Self {
            scheme: Some("basic".into()),
            ..Self::of("http")
        }
    }

    /// An API key in a header, `X-API-Key` for `toxi-auth`.
    pub fn api_key_header(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            location: Some("header".into()),
            ..Self::of("apiKey")
        }
    }

    /// An API key in a cookie, a session id say.
    pub fn api_key_cookie(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            location: Some("cookie".into()),
            ..Self::of("apiKey")
        }
    }

    /// Set the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}
