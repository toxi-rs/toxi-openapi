//! [`Operation`] and what hangs off it.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::SecurityRequirement;
use crate::schema::Schema;

/// One method on one path.
///
/// OpenAPI wants at least one response on every operation. The generator
/// adds a `200` when nothing else did; by hand, add one yourself.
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Operation {
    /// Tags, for grouping in docs pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// One line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// The rest. Markdown is fine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A name unique in the document, used by client generators.
    #[serde(rename = "operationId", default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// Path, query, header and cookie parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<Parameter>>,
    /// The body. OpenAPI spells it `requestBody`.
    #[serde(rename = "requestBody", default, skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    /// Responses by status code, `"200"`, `"404"`, `"default"`.
    #[serde(default)]
    pub responses: BTreeMap<String, Response>,
    /// Marked as going away.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
    /// Security for this operation, replacing the document's. An empty
    /// list means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
}

impl Operation {
    /// Set the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add a tag.
    pub fn add_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.get_or_insert_with(Vec::new).push(tag.into());
        self
    }

    /// Add a parameter.
    pub fn add_parameter(mut self, parameter: Parameter) -> Self {
        self.parameters.get_or_insert_with(Vec::new).push(parameter);
        self
    }

    /// Set the request body.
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

    /// Add a response. The same status twice keeps the last.
    pub fn add_response(mut self, status_code: impl Into<String>, response: Response) -> Self {
        self.responses.insert(status_code.into(), response);
        self
    }

    /// Require a security scheme, by the name it was registered under.
    pub fn add_security(mut self, scheme: impl Into<String>) -> Self {
        let mut req = SecurityRequirement::new();
        req.insert(scheme.into(), Vec::new());
        self.security.get_or_insert_with(Vec::new).push(req);
        self
    }
}

/// Where a parameter is read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterLocation {
    /// The query string.
    Query,
    /// A path segment.
    Path,
    /// A header.
    Header,
    /// A cookie.
    Cookie,
}

/// A request parameter.
///
/// [`Parameter::path`] is required, since a path parameter always is. The
/// others are optional until you call [`Parameter::required`].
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Its name.
    pub name: String,
    /// `query`, `path`, `header` or `cookie`.
    #[serde(rename = "in")]
    pub location: String,
    /// What it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether a request must send it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Its schema.
    pub schema: Schema,
}

impl Parameter {
    /// A parameter in `location`.
    pub fn new(name: impl Into<String>, location: ParameterLocation, schema: Schema) -> Self {
        let location = match location {
            ParameterLocation::Query => "query",
            ParameterLocation::Path => "path",
            ParameterLocation::Header => "header",
            ParameterLocation::Cookie => "cookie",
        };
        Self {
            name: name.into(),
            location: location.to_string(),
            description: None,
            required: None,
            schema,
        }
    }

    /// A query parameter.
    pub fn query(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Query, schema)
    }

    /// A path parameter, required.
    pub fn path(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Path, schema).required(true)
    }

    /// A header.
    pub fn header(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Header, schema)
    }

    /// A cookie.
    pub fn cookie(name: impl Into<String>, schema: Schema) -> Self {
        Self::new(name, ParameterLocation::Cookie, schema)
    }

    /// Set the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether it is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }
}

/// A request body.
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestBody {
    /// What it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether a request must send one.
    #[serde(default)]
    pub required: bool,
    /// Media types to schemas.
    pub content: BTreeMap<String, MediaType>,
}

impl RequestBody {
    /// A required body of one media type.
    pub fn new(content_type: impl Into<String>, schema: Schema) -> Self {
        Self {
            description: None,
            required: true,
            content: BTreeMap::from([(content_type.into(), MediaType { schema })]),
        }
    }

    /// A required `application/json` body.
    pub fn json(schema: Schema) -> Self {
        Self::new("application/json", schema)
    }

    /// Set the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set whether it is required.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
}

/// A response.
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    /// What it means. OpenAPI requires one.
    pub description: String,
    /// Media types to schemas, if it has a body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<BTreeMap<String, MediaType>>,
}

impl Response {
    /// A response with no body.
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            content: None,
        }
    }

    /// A response with a body of one media type.
    pub fn with_content(
        description: impl Into<String>,
        content_type: impl Into<String>,
        schema: Schema,
    ) -> Self {
        Self {
            description: description.into(),
            content: Some(BTreeMap::from([(content_type.into(), MediaType { schema })])),
        }
    }

    /// A response with an `application/json` body.
    pub fn json(description: impl Into<String>, schema: Schema) -> Self {
        Self::with_content(description, "application/json", schema)
    }
}

/// The schema for one media type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaType {
    /// The schema.
    pub schema: Schema,
}

#[cfg(test)]
mod wire_names {
    use super::*;

    // OpenAPI is camelCase on the wire; a body under request_body is invisible
    #[test]
    fn a_request_body_is_named_the_way_openapi_names_it() {
        let operation = Operation::default()
            .add_response("200", Response::new("ok"))
            .with_request_body(RequestBody::json(Schema::string()));
        let json = serde_json::to_value(&operation).expect("serialize");
        assert!(json.get("requestBody").is_some(), "{json}");
        assert!(json.get("request_body").is_none(), "{json}");
    }

    #[test]
    fn the_camel_case_name_deserializes() {
        let json = serde_json::json!({
            "requestBody": { "description": "the thing", "required": true, "content": {} },
            "operationId": "make",
            "responses": {}
        });
        let operation: Operation = serde_json::from_value(json).expect("deserialize");
        assert!(operation.request_body.is_some());
        assert_eq!(operation.operation_id.as_deref(), Some("make"));
    }
}
