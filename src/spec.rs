//! The document types: [`OpenApiSpec`] down to [`MediaType`].
//!
//! Plain data with serde attributes that match the OpenAPI wire names.
//! [`crate::OpenApiBuilder`] is the comfortable way to assemble them.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::schema::Schema;

/// An OpenAPI document.
///
/// [`OpenApiBuilder`] is the pleasant way to build one. Reach for the
/// fields directly for the parts the builder does not cover, `components`
/// being the one.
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiSpec {
    /// OpenAPI specification version (e.g. `3.1.0`).
    pub openapi: String,
    /// API information metadata.
    pub info: Info,
    /// Map of path strings to their definitions.
    pub paths: HashMap<String, PathItem>,
    /// Reusable components (schemas, parameters, responses).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,
    /// API server definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
}

/// API information metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Info {
    /// API title.
    pub title: String,
    /// API version string.
    pub version: String,
    /// Optional API description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// API server definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Server {
    /// Server URL.
    pub url: String,
    /// Optional server description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The operations on one path.
///
/// Four methods, `get`, `post`, `put` and `delete`. A route using `patch`,
/// `head`, `options` or `trace` has no place to go here.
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
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PathItem {
    /// GET operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub get: Option<Operation>,
    /// POST operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post: Option<Operation>,
    /// PUT operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put: Option<Operation>,
    /// DELETE operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete: Option<Operation>,
}

impl PathItem {
    /// Set the GET operation for this path.
    pub fn with_get(mut self, operation: Operation) -> Self {
        self.get = Some(operation);
        self
    }

    /// Set the POST operation for this path.
    pub fn with_post(mut self, operation: Operation) -> Self {
        self.post = Some(operation);
        self
    }

    /// Set the PUT operation for this path.
    pub fn with_put(mut self, operation: Operation) -> Self {
        self.put = Some(operation);
        self
    }

    /// Set the DELETE operation for this path.
    pub fn with_delete(mut self, operation: Operation) -> Self {
        self.delete = Some(operation);
        self
    }
}

/// One operation on one method of one path.
///
/// `responses` has no `skip_serializing_if`, so it is always written, and
/// an operation with no responses is not valid OpenAPI. Give every one at
/// least a `200`.
///
/// ```rust
/// use toxi_openapi::{get_operation, Parameter, Response, Schema};
///
/// let op = get_operation("Fetch a user")
///     .with_description("By id.")
///     .add_tag("users")
///     .add_parameter(Parameter::path("id", Schema::integer()))
///     .add_response("200", Response::json("the user", Schema::string()));
///
/// let json = serde_json::to_value(&op).unwrap();
/// assert_eq!(json["summary"], "Fetch a user");
/// assert_eq!(json["parameters"][0]["required"], true);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Operation {
    /// Short summary of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Detailed description of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// API tags for grouping operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Parameters for the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<Parameter>>,
    /// Request body schema. OpenAPI spells this one `requestBody`, and a
    /// reader that does not find that key shows the operation as taking
    /// no body at all.
    #[serde(rename = "requestBody", skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    /// Possible responses keyed by status code.
    pub responses: HashMap<String, Response>,
}

impl Operation {
    /// Set the operation description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add a tag to the operation.
    pub fn add_tag(mut self, tag: impl Into<String>) -> Self {
        let tags = self.tags.get_or_insert_with(Vec::new);
        tags.push(tag.into());
        self
    }

    /// Add a parameter to the operation.
    pub fn add_parameter(mut self, parameter: Parameter) -> Self {
        let parameters = self.parameters.get_or_insert_with(Vec::new);
        parameters.push(parameter);
        self
    }

    /// Set the request body.
    ///
    /// Serializes under `requestBody`, the name OpenAPI uses and the one
    /// Swagger UI and the client generators look for.
    ///
    /// ```rust
    /// use toxi_openapi::{post_operation, RequestBody, Response, Schema};
    ///
    /// let op = post_operation("Create")
    ///     .with_request_body(RequestBody::json(Schema::string()))
    ///     .add_response("201", Response::new("made"));
    ///
    /// let json = serde_json::to_value(&op).unwrap();
    /// assert!(json.get("requestBody").is_some());
    /// ```
    pub fn with_request_body(mut self, request_body: RequestBody) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// Add a response by status code.
    ///
    /// Inserts into a map, so a second call with the same code replaces
    /// the first.
    pub fn add_response(mut self, status_code: impl Into<String>, response: Response) -> Self {
        self.responses.insert(status_code.into(), response);
        self
    }
}

/// Location of a parameter in the request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterLocation {
    /// Query parameter.
    Query,
    /// Path parameter.
    Path,
    /// Header parameter.
    Header,
    /// Cookie parameter.
    Cookie,
}

/// A request parameter.
///
/// [`Parameter::path`] sets `required: true`, because a path parameter
/// always is. The other three constructors leave `required` unset, which a
/// reader takes as false; call [`Parameter::required`] where it matters.
///
/// ```rust
/// use toxi_openapi::{Parameter, Schema};
///
/// let required = Parameter::path("id", Schema::integer());
/// assert_eq!(required.required, Some(true));
///
/// let optional = Parameter::query("page", Schema::integer());
/// assert_eq!(optional.required, None);
/// assert_eq!(optional.location, "query");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    /// Parameter name.
    pub name: String,
    /// Parameter location (`query`, `path`, `header`, or `cookie`).
    #[serde(rename = "in")]
    pub location: String,
    /// Optional parameter description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the parameter is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Parameter schema.
    pub schema: Schema,
}

impl Parameter {
    /// Create a new parameter with the given name, location, and schema.
    pub fn new(
        name: impl Into<String>,
        location: ParameterLocation,
        schema: Schema,
    ) -> Self {
        let location = match location {
            ParameterLocation::Query => "query",
            ParameterLocation::Path => "path",
            ParameterLocation::Header => "header",
            ParameterLocation::Cookie => "cookie",
        }
        .to_string();

        Self {
            name: name.into(),
            location,
            description: None,
            required: None,
            schema,
        }
    }

    /// Create a query parameter.
    pub fn query(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Query, schema)
    }

    /// Create a path parameter (required by default).
    pub fn path(name: impl Into<String>, schema: Schema) -> Self {
        let mut p = Self::new(name, ParameterLocation::Path, schema);
        p.required = Some(true);
        p
    }

    /// Create a header parameter.
    pub fn header(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Header, schema)
    }

    /// Create a cookie parameter.
    pub fn cookie(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Cookie, schema)
    }

    /// Set the parameter description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether the parameter is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }
}

/// A request body definition.
///
/// [`RequestBody::json`] sets `required: true` and one
/// `application/json` entry.
///
/// ```rust
/// use toxi_openapi::{RequestBody, Schema};
///
/// let body = RequestBody::json(Schema::string()).with_description("the name");
/// assert!(body.required);
/// assert!(body.content.contains_key("application/json"));
///
/// assert!(!RequestBody::json(Schema::string()).required(false).required);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestBody {
    /// Optional body description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the body is required.
    pub required: bool,
    /// Map of media types to their schemas.
    pub content: HashMap<String, MediaType>,
}

impl RequestBody {
    /// Create a request body with JSON content.
    pub fn json(schema: Schema) -> Self {
        let mut content = HashMap::new();
        content.insert("application/json".to_string(), MediaType { schema });
        Self {
            description: None,
            required: true,
            content,
        }
    }

    /// Set the request body description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether the request body is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// An API response.
///
/// [`Response::new`] carries a description and no body;
/// [`Response::json`] adds one `application/json` schema.
///
/// ```rust
/// use toxi_openapi::{Response, Schema};
///
/// let empty = Response::new("no content");
/// assert!(empty.content.is_none());
///
/// let body = Response::json("the user", Schema::string());
/// assert!(body.content.unwrap().contains_key("application/json"));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    /// Response description.
    pub description: String,
    /// Optional response content by media type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<HashMap<String, MediaType>>,
}

impl Response {
    /// Create a new response with the given description.
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            content: None,
        }
    }

    /// Create a JSON response with the given description and schema.
    pub fn json(description: impl Into<String>, schema: Schema) -> Self {
        let mut content = HashMap::new();
        content.insert("application/json".to_string(), MediaType { schema });
        Self {
            description: description.into(),
            content: Some(content),
        }
    }
}

/// A media type definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaType {
    /// Media type schema.
    pub schema: Schema,
}

/// Reusable components container.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Components {
    /// Map of schema names to their definitions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schemas: Option<HashMap<String, Schema>>,
}

#[cfg(test)]
mod wire_names {
    use super::*;

    /// OpenAPI is camelCase on the wire. A described body serialized under
    /// `request_body` is invisible to Swagger UI and to every generator,
    /// so the operation reads as taking no body.
    #[test]
    fn a_request_body_is_named_the_way_openapi_names_it() {
        let mut responses = HashMap::new();
        responses.insert(
            "200".to_string(),
            Response {
                description: "ok".into(),
                content: None,
            },
        );
        let operation = Operation {
            summary: Some("create a thing".into()),
            responses,
            ..Default::default()
        }
        .with_request_body(RequestBody {
            description: Some("the thing".into()),
            required: true,
            content: HashMap::new(),
        });

        let json = serde_json::to_value(&operation).expect("serialize");
        assert!(
            json.get("requestBody").is_some(),
            "no requestBody key in {json}"
        );
        assert!(
            json.get("request_body").is_none(),
            "the snake_case key is still there: {json}"
        );
    }

    /// And it reads back, so a spec this crate wrote round-trips.
    #[test]
    fn the_camel_case_name_deserializes() {
        let json = serde_json::json!({
            "requestBody": { "description": "the thing", "required": true, "content": {} },
            "responses": {}
        });
        let operation: Operation = serde_json::from_value(json).expect("deserialize");
        assert!(operation.request_body.is_some());
    }
}
