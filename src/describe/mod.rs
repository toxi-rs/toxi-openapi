//! How handler argument and return types describe themselves.
//!
//! [`OperationInput`] is implemented for every Toxi extractor and
//! [`OperationOutput`] for what a handler returns. Implement
//! [`OperationInput`] for your own extractor to say what it reads:
//!
//! ```rust
//! use toxi_core::{Error, FromRequest, Request, Result};
//! use toxi_openapi::{DescribeCx, OperationInput, Parameter, Schema};
//!
//! struct TenantId(String);
//!
//! impl FromRequest for TenantId {
//!     async fn from_request(req: &mut Request) -> Result<Self> {
//!         req.headers()
//!             .get("x-tenant")
//!             .and_then(|v| v.to_str().ok())
//!             .map(|v| TenantId(v.to_string()))
//!             .ok_or_else(|| Error::BadRequest("no tenant".into()))
//!     }
//! }
//!
//! impl OperationInput for TenantId {
//!     fn describe(cx: &mut DescribeCx<'_>) {
//!         cx.add_parameter(Parameter::header("x-tenant", Schema::string()).required(true));
//!     }
//! }
//! ```

use schemars::JsonSchema;

use crate::generate::Schemas;
use crate::schema::Schema;
use crate::spec::{Operation, Parameter, RequestBody, Response};

pub(crate) mod impls;
pub(crate) mod params;

/// What a request part adds to an operation.
pub trait OperationInput {
    /// Add parameters, a body or security to the operation.
    fn describe(cx: &mut DescribeCx<'_>);
}

/// What a return type adds to an operation, usually a `200`.
pub trait OperationOutput {
    /// Add responses to the operation.
    fn describe(cx: &mut DescribeCx<'_>);
}

/// The operation being written, handed to [`OperationInput::describe`] and
/// [`OperationOutput::describe`].
pub struct DescribeCx<'a> {
    pub(crate) op: &'a mut Operation,
    pub(crate) schemas: &'a mut Schemas,
    pub(crate) path_names: &'a [String],
    pub(crate) hidden: bool,
}

impl<'a> DescribeCx<'a> {
    /// The operation itself, for anything the helpers do not cover.
    pub fn operation(&mut self) -> &mut Operation {
        self.op
    }

    /// The names of the path parameters, in pattern order.
    pub fn path_names(&self) -> &[String] {
        self.path_names
    }

    /// A schema for a type the client sends. Named types become a `$ref`
    /// into `components`.
    pub fn input_schema<T: JsonSchema + ?Sized>(&mut self) -> Schema {
        self.schemas.input::<T>()
    }

    /// A schema for a type the server sends. Serialize rules apply, so a
    /// field with `skip_serializing_if` is optional here.
    pub fn output_schema<T: JsonSchema + ?Sized>(&mut self) -> Schema {
        self.schemas.output::<T>()
    }

    /// Add a parameter. One with the same name and location is replaced.
    pub fn add_parameter(&mut self, parameter: Parameter) {
        let list = self.op.parameters.get_or_insert_with(Vec::new);
        list.retain(|p| !(p.name == parameter.name && p.location == parameter.location));
        list.push(parameter);
    }

    /// Set the request body.
    pub fn set_request_body(&mut self, body: RequestBody) {
        self.op.request_body = Some(body);
    }

    /// Add a response. A status already there keeps its body and takes
    /// this description only if it had the placeholder one.
    pub fn add_response(&mut self, status: impl Into<String>, response: Response) {
        let status = status.into();
        match self.op.responses.get_mut(&status) {
            Some(old) if old.content.is_some() && response.content.is_none() => {
                old.description = response.description;
            }
            _ => {
                self.op.responses.insert(status, response);
            }
        }
    }

    /// Require a security scheme on this operation.
    pub fn add_security(&mut self, scheme: &str) {
        let req = crate::spec::SecurityRequirement::from([(scheme.to_string(), Vec::new())]);
        let list = self.op.security.get_or_insert_with(Vec::new);
        if !list.contains(&req) {
            list.push(req);
        }
    }

    /// Mark the operation as needing no security, whatever the document
    /// says.
    pub fn public(&mut self) {
        self.op.security = Some(Vec::new());
    }

    /// Set the summary.
    pub fn summary(&mut self, text: &str) {
        self.op.summary = Some(text.to_string());
    }

    /// Set the description.
    pub fn description(&mut self, text: &str) {
        self.op.description = Some(text.to_string());
    }

    /// Add a tag.
    pub fn tag(&mut self, tag: &str) {
        let tags = self.op.tags.get_or_insert_with(Vec::new);
        if !tags.iter().any(|t| t == tag) {
            tags.push(tag.to_string());
        }
    }

    /// Set the operation id.
    pub fn operation_id(&mut self, id: &str) {
        self.op.operation_id = Some(id.to_string());
    }

    /// Mark the operation deprecated.
    pub fn deprecated(&mut self) {
        self.op.deprecated = true;
    }

    /// Leave the operation out of the document.
    pub fn hide(&mut self) {
        self.hidden = true;
    }
}

/// `"200"` with a JSON body of this schema.
pub(crate) fn ok_json(schema: Schema) -> Response {
    Response::json("OK", schema)
}
