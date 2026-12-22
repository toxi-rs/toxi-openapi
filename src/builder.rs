//! [`OpenApiBuilder`] and the two operation helpers.

use std::collections::HashMap;

use crate::spec::{Info, OpenApiSpec, Operation, PathItem, Server};

/// Builds an [`OpenApiSpec`].
///
/// `new` stamps `"openapi": "3.1.0"`. There is no method for
/// `components`: set the field on the value `build` returns.
///
/// ```rust
/// use toxi_openapi::OpenApiBuilder;
///
/// let builder = OpenApiBuilder::new("Users API", "1.0.0")
///     .description("Everything about users")
///     .server("https://api.example.com", Some("production".to_string()));
///
/// // to_json borrows, so it goes before build consumes the builder
/// assert!(builder.to_json().unwrap().contains("\"title\": \"Users API\""));
///
/// let spec = builder.build();
/// assert_eq!(spec.openapi, "3.1.0");
/// ```
pub struct OpenApiBuilder {
    spec: OpenApiSpec,
}

impl OpenApiBuilder {
    /// Create a new builder with the given title and version.
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            spec: OpenApiSpec {
                openapi: "3.1.0".to_string(),
                info: Info {
                    title: title.into(),
                    version: version.into(),
                    description: None,
                },
                paths: HashMap::new(),
                components: None,
                servers: None,
            },
        }
    }

    /// Set the API description.
    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.spec.info.description = Some(desc.into());
        self
    }

    /// Add a server URL.
    pub fn server(mut self, url: impl Into<String>, description: Option<String>) -> Self {
        let servers = self.spec.servers.get_or_insert_with(Vec::new);
        servers.push(Server {
            url: url.into(),
            description,
        });
        self
    }

    /// Add a path item.
    ///
    /// Inserts into a `HashMap`, so a second call with the same path
    /// replaces the first, and the key order in the serialized document
    /// moves between runs. Sort it yourself before committing the output
    /// to a repository.
    pub fn path(mut self, path: impl Into<String>, item: PathItem) -> Self {
        self.spec.paths.insert(path.into(), item);
        self
    }

    /// Build the final [`OpenApiSpec`].
    pub fn build(self) -> OpenApiSpec {
        self.spec
    }

    /// Serialize the spec to pretty-printed JSON.
    ///
    /// Borrows, so call it before [`OpenApiBuilder::build`].
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.spec)
    }
}

/// An [`Operation`] with its summary set and nothing else.
///
/// Identical to [`post_operation`] in what it returns; the two names are
/// there to say which one you meant at the call site.
///
/// ```rust
/// use toxi_openapi::get_operation;
///
/// let op = get_operation("List users");
/// assert_eq!(op.summary.as_deref(), Some("List users"));
/// assert!(op.responses.is_empty());
/// ```
pub fn get_operation(summary: impl Into<String>) -> Operation {
    Operation {
        summary: Some(summary.into()),
        description: None,
        tags: None,
        parameters: None,
        request_body: None,
        responses: HashMap::new(),
    }
}

/// An [`Operation`] with its summary set and nothing else.
///
/// See [`get_operation`].
pub fn post_operation(summary: impl Into<String>) -> Operation {
    Operation {
        summary: Some(summary.into()),
        description: None,
        tags: None,
        parameters: None,
        request_body: None,
        responses: HashMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Schema, ToSchema};
    use crate::serve::generate_docs_html;
    use crate::spec::{Parameter, Response};

    #[test]
    fn test_openapi_builder() {
        let spec = OpenApiBuilder::new("Test API", "1.0.0")
            .description("A test API")
            .server("http://localhost:8080", Some("Local server".to_string()))
            .build();

        assert_eq!(spec.info.title, "Test API");
        assert_eq!(spec.info.version, "1.0.0");
    }

    #[test]
    fn test_operation_builder_helpers() {
        let operation = get_operation("Get users")
            .with_description("Return users")
            .add_tag("users")
            .add_parameter(Parameter::query("page", Schema::integer()).required(false))
            .add_response("200", Response::json("ok", Schema::array(Schema::string())));

        assert_eq!(operation.summary.as_deref(), Some("Get users"));
        assert_eq!(operation.tags.as_ref().map(Vec::len), Some(1));
        assert!(operation.responses.contains_key("200"));
    }

    #[test]
    fn test_generate_docs_html_escapes_title() {
        let spec = OpenApiBuilder::new("<script>x</script>", "1.0.0").build();
        let html = generate_docs_html(&spec);
        assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
        assert!(!html.contains("<title><script>x</script>"));
    }

    #[test]
    fn to_schema_infers_basic_types() {
        let string_schema = <String as ToSchema>::schema();
        let vec_schema = <Vec<i32> as ToSchema>::schema();
        assert!(matches!(string_schema, Schema::Simple { .. }));
        assert!(matches!(vec_schema, Schema::Array { .. }));
    }
}
