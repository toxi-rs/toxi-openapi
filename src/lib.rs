//! # Toxi OpenAPI
//!
//! Write an OpenAPI 3.1 document by hand and serve it, with Swagger UI,
//! from a Toxi router.
//!
//! ```rust
//! use toxi_core::Router;
//! use toxi_openapi::{
//!     get_operation, AutoDocs, OpenApiBuilder, Parameter, PathItem, Response, Schema,
//! };
//!
//! let spec = OpenApiBuilder::new("Users API", "1.0.0")
//!     .description("Everything about users")
//!     .server("https://api.example.com", None)
//!     .path(
//!         "/users",
//!         PathItem::default().with_get(
//!             get_operation("List users")
//!                 .add_tag("users")
//!                 .add_parameter(Parameter::query("page", Schema::integer()))
//!                 .add_response("200", Response::json("a page", Schema::array(Schema::string()))),
//!         ),
//!     )
//!     .build();
//!
//! // GET /openapi.json and GET /api/docs
//! let _router = Router::new().with_auto_docs(spec);
//! ```
//!
//! The document is written by hand: nothing is read from your routes.
//! [`ToSchema`] gives schemas for common Rust types, and [`Schema`] builds
//! the rest.
//!
//! [`AutoDocs::with_auto_docs`] adds `GET /openapi.json` and
//! `GET /api/docs` to a [`Router`](toxi_core::Router). To serve them at
//! other paths, call [`generate_docs_html`] yourself.
//!
//! See the README for a full walkthrough.

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;

/// [`OpenApiBuilder`] and the operation helpers.
pub mod builder;
/// [`Schema`] and [`ToSchema`].
pub mod schema;
/// Serving the document and the Swagger UI page.
pub mod serve;
/// The document types.
pub mod spec;

pub use builder::{get_operation, post_operation, OpenApiBuilder};
pub use schema::{Schema, ToSchema};
pub use serve::{generate_docs_html, AutoDocs};
pub use spec::{
    Components, Info, MediaType, OpenApiSpec, Operation, Parameter, ParameterLocation, PathItem,
    RequestBody, Response, Server,
};
