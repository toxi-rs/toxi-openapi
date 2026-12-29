//! # Toxi OpenAPI
//!
//! An OpenAPI 3.1 document written from your routes and handler types, and
//! a docs page to read it in.
//!
//! ```rust
//! use serde::{Deserialize, Serialize};
//! use toxi_core::{Json, Path, Result, Router};
//! use toxi_openapi::{api, JsonSchema, OpenApiExt};
//!
//! #[derive(Serialize, JsonSchema)]
//! struct User {
//!     id: u64,
//!     name: String,
//! }
//!
//! /// Fetch a user
//! ///
//! /// 404 when there is no such user.
//! #[api(tag = "users", response(404, "no such user"))]
//! async fn show(Path(id): Path<u64>) -> Result<Json<User>> {
//!     Ok(Json(User { id, name: "Ada".into() }))
//! }
//!
//! let mut router = Router::new();
//! router.get("/users/:id", show);
//! router.openapi("/openapi.json").title("Users API").docs_ui("/docs");
//! ```
//!
//! - Paths, methods and path parameters come from the router.
//! - Parameter, body and response types come from the handler's
//!   arguments and return type, through [`JsonSchema`], which reads your
//!   serde attributes.
//! - `#[api]` adds the doc comment as summary and description, and takes
//!   tags, extra responses and security. A route without it is still in
//!   the document, with what the router alone knows.
//!
//! [`OpenApiBuilder`] is still here for writing a document by hand.
//!
//! See the README for a full walkthrough.

#![warn(missing_docs)]

// the README and docs pages are compiled as doctests
#[cfg(doctest)]
mod prose {
    #[doc = include_str!("../README.md")]
    pub struct Readme;
    #[doc = include_str!("../docs/how-it-works.md")]
    pub struct HowItWorks;
    #[doc = include_str!("../docs/recipes.md")]
    pub struct Recipes;
}

/// [`OpenApiBuilder`] and the operation helpers, for documents by hand.
pub mod builder;
/// How types describe themselves: [`OperationInput`], [`OperationOutput`].
pub mod describe;
mod docs;
mod generate;
#[doc(hidden)]
pub mod private;
/// [`Schema`] and [`ToSchema`].
pub mod schema;
/// Serving a hand-written document with [`AutoDocs`].
pub mod serve;
/// The document types.
pub mod spec;
mod ui;

pub use builder::{get_operation, post_operation, OpenApiBuilder};
pub use describe::{DescribeCx, OperationInput, OperationOutput};
pub use docs::{Docs, OpenApiExt};
pub use generate::OpenApi;
pub use schema::{Schema, ToSchema};
pub use serve::{generate_docs_html, AutoDocs};
pub use spec::{
    Components, Info, MediaType, OpenApiSpec, Operation, Parameter, ParameterLocation, PathItem,
    RequestBody, Response, SecurityRequirement, SecurityScheme, Server, Tag,
};
pub use ui::Ui;

/// Describe a handler: doc comment, tags, responses, security.
///
/// See the crate README for every option.
pub use toxi_macros::api_direct as api;

/// The derive and trait for schemas. Re-exported from `schemars`.
pub use schemars::JsonSchema;

/// `schemars` itself, for `#[schemars(crate = "toxi_openapi::schemars")]`.
pub use schemars;
