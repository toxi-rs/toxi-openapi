//! The document types: [`OpenApiSpec`] down to [`MediaType`].
//!
//! Plain data with serde attributes that match the OpenAPI wire names.
//! Maps are `BTreeMap`, so the JSON comes out in the same order every
//! time and a committed copy diffs cleanly.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::schema::Schema;

mod operation;
mod security;

pub use operation::{
    MediaType, Operation, Parameter, ParameterLocation, RequestBody, Response,
};
pub use security::{SecurityRequirement, SecurityScheme};

/// An OpenAPI document.
///
/// ```rust
/// use toxi_openapi::OpenApiBuilder;
///
/// let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
/// let json = serde_json::to_value(&spec).unwrap();
///
/// assert_eq!(json["openapi"], "3.1.0");
/// assert!(json.get("servers").is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenApiSpec {
    /// The OpenAPI version, `3.1.0`.
    pub openapi: String,
    /// Title, version and description.
    pub info: Info,
    /// Where the API is served.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
    /// Path templates, `/users/{id}`, to their operations.
    #[serde(default)]
    pub paths: BTreeMap<String, PathItem>,
    /// Shared schemas and security schemes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,
    /// Security every operation needs unless it says otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
    /// Tag descriptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,
}

impl OpenApiSpec {
    /// The document as pretty JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }
}

/// Title, version and description.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Info {
    /// API title.
    pub title: String,
    /// API version, yours, not OpenAPI's.
    pub version: String,
    /// What the API is for. Markdown is fine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A server the API is reachable at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Server {
    /// Its URL.
    pub url: String,
    /// What it is, `production`, `staging`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A tag with a description, shown as a section heading in docs pages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    /// The tag operations use.
    pub name: String,
    /// What is under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The operations on one path, one per method.
///
/// ```rust
/// use toxi_openapi::{get_operation, post_operation, PathItem, Response};
///
/// let item = PathItem::default()
///     .with_get(get_operation("List").add_response("200", Response::new("ok")))
///     .with_post(post_operation("Create").add_response("201", Response::new("made")));
///
/// assert!(item.get.is_some());
/// assert!(item.put.is_none());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PathItem {
    /// `GET`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get: Option<Operation>,
    /// `PUT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub put: Option<Operation>,
    /// `POST`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<Operation>,
    /// `DELETE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete: Option<Operation>,
    /// `OPTIONS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Operation>,
    /// `HEAD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Operation>,
    /// `PATCH`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<Operation>,
    /// `TRACE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<Operation>,
}

impl PathItem {
    /// Set the `GET` operation.
    pub fn with_get(mut self, operation: Operation) -> Self {
        self.get = Some(operation);
        self
    }

    /// Set the `POST` operation.
    pub fn with_post(mut self, operation: Operation) -> Self {
        self.post = Some(operation);
        self
    }

    /// Set the `PUT` operation.
    pub fn with_put(mut self, operation: Operation) -> Self {
        self.put = Some(operation);
        self
    }

    /// Set the `DELETE` operation.
    pub fn with_delete(mut self, operation: Operation) -> Self {
        self.delete = Some(operation);
        self
    }

    /// Set the `PATCH` operation.
    pub fn with_patch(mut self, operation: Operation) -> Self {
        self.patch = Some(operation);
        self
    }

    /// The slot for a method, or `None` for a method OpenAPI has no field
    /// for.
    pub fn slot(&mut self, method: &http::Method) -> Option<&mut Option<Operation>> {
        Some(match *method {
            http::Method::GET => &mut self.get,
            http::Method::PUT => &mut self.put,
            http::Method::POST => &mut self.post,
            http::Method::DELETE => &mut self.delete,
            http::Method::OPTIONS => &mut self.options,
            http::Method::HEAD => &mut self.head,
            http::Method::PATCH => &mut self.patch,
            http::Method::TRACE => &mut self.trace,
            _ => return None,
        })
    }

    /// Every operation present, in document order.
    pub fn operations_mut(&mut self) -> impl Iterator<Item = &mut Operation> {
        [
            &mut self.get,
            &mut self.put,
            &mut self.post,
            &mut self.delete,
            &mut self.options,
            &mut self.head,
            &mut self.patch,
            &mut self.trace,
        ]
        .into_iter()
        .filter_map(Option::as_mut)
    }
}

/// Shared pieces operations refer to.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Components {
    /// Schemas by name, the target of `#/components/schemas/{name}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schemas: Option<BTreeMap<String, Schema>>,
    /// Security schemes by name.
    #[serde(
        rename = "securitySchemes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub security_schemes: Option<BTreeMap<String, SecurityScheme>>,
}
