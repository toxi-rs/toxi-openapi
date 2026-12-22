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
//! ## What is inferred, and what is not
//!
//! **Not inferred: anything about your routes.** Nothing here looks at the
//! router. There is no derive macro, no attribute on a handler, and no
//! reflection over extractors or return types. Paths, methods, parameters,
//! request bodies and responses are all values you write, and keeping the
//! document in step with the handlers is your job. [`AutoDocs`] mounts the
//! document you built; it does not build one.
//!
//! **Inferred: a schema for a few Rust types,** through [`ToSchema`], which
//! is implemented for `String`, `bool`, `i32`, `i64`, `u32`, `u64`, `f32`,
//! `f64` and `Vec<T>`. Nothing else, including `&str`, the smaller and the
//! pointer sized integers, `Option<T>`, maps and your own structs.
//!
//! What the type model does not reach: `$ref`, `oneOf`, `anyOf`, `enum`,
//! `format`, `nullable`, an object's `required` list, and the `patch`,
//! `head`, `options` and `trace` methods, since [`PathItem`] holds four.
//! A document needing those is one to write as JSON and serve as a file.
//!
//! ## Serving it
//!
//! [`AutoDocs::with_auto_docs`] adds `GET /openapi.json` and
//! `GET /api/docs` to a [`Router`](toxi_core::Router). Both bodies are
//! rendered once at mount and served as shared bytes, so a hit on either
//! serializes nothing. The paths are fixed; to put the UI elsewhere, call
//! [`generate_docs_html`] yourself and serve the result.
//!
//! The README works all of this through, including the edges: `responses`
//! is always serialized even when empty, `paths` is a `HashMap` so its key
//! order moves between runs, and [`Schema`] serializes to OpenAPI without
//! reading back.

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
