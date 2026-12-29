//! [`OpenApi`]: a document written from a router.

use std::any::TypeId;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use toxi_core::router::describe::{Input, Output, RouteInfo};
use toxi_core::Router;

use crate::describe::{ok_json, DescribeCx};
use crate::private::HandlerDoc;
use crate::schema::Schema;
use crate::spec::{
    Info, OpenApiSpec, Operation, Parameter, RequestBody, Response, SecurityScheme, Server, Tag,
};

mod path;
mod schemas;

pub(crate) use schemas::Schemas;

type Hook = Arc<dyn Fn(&mut OpenApiSpec) + Send + Sync>;

/// What goes around the routes: title, servers, security.
///
/// [`OpenApi::document`] writes the document for a router. Most apps go
/// through [`OpenApiExt::openapi`](crate::OpenApiExt::openapi), which
/// takes the same settings and serves the result.
///
/// ```rust
/// use toxi_core::{Json, Router};
/// use toxi_openapi::OpenApi;
///
/// async fn hello() -> Json<String> {
///     Json("hi".to_string())
/// }
///
/// let mut router = Router::new();
/// router.get("/hello", hello);
///
/// let spec = OpenApi::new("Greeter", "1.0.0").document(&router);
/// let op = spec.paths["/hello"].get.as_ref().unwrap();
/// assert_eq!(op.operation_id.as_deref(), Some("hello"));
/// assert!(op.responses.contains_key("200"));
/// ```
#[derive(Clone)]
pub struct OpenApi {
    info: Info,
    servers: Vec<Server>,
    tags: Vec<Tag>,
    schemes: BTreeMap<String, SecurityScheme>,
    security: Vec<String>,
    nested: Vec<(String, Router)>,
    strict: bool,
    hooks: Vec<Hook>,
}

impl OpenApi {
    /// Start with a title and your API's version.
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            info: Info {
                title: title.into(),
                version: version.into(),
                description: None,
            },
            servers: Vec::new(),
            tags: Vec::new(),
            schemes: BTreeMap::new(),
            security: Vec::new(),
            nested: Vec::new(),
            strict: cfg!(feature = "strict"),
            hooks: Vec::new(),
        }
    }

    /// Set the title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.info.title = title.into();
        self
    }

    /// Set your API's version.
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.info.version = version.into();
        self
    }

    /// Set the description. Markdown is fine.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.info.description = Some(text.into());
        self
    }

    /// Add a server URL.
    pub fn server(mut self, url: impl Into<String>) -> Self {
        self.servers.push(Server {
            url: url.into(),
            description: None,
        });
        self
    }

    /// Describe a tag. Tags used by operations show up without this; this
    /// adds a description and fixes the order.
    pub fn tag(mut self, name: impl Into<String>, description: impl Into<String>) -> Self {
        self.tags.push(Tag {
            name: name.into(),
            description: Some(description.into()),
        });
        self
    }

    /// Add a security scheme under a name operations refer to.
    pub fn security_scheme(mut self, name: impl Into<String>, scheme: SecurityScheme) -> Self {
        self.schemes.insert(name.into(), scheme);
        self
    }

    /// Add `bearer`: a JWT in `Authorization: Bearer`, as `toxi-auth` reads it.
    pub fn bearer_auth(self) -> Self {
        self.security_scheme("bearer", SecurityScheme::bearer_jwt())
    }

    /// Add `api_key`: a key in `X-API-Key`, as `toxi-auth` reads it.
    pub fn api_key_auth(self) -> Self {
        self.security_scheme("api_key", SecurityScheme::api_key_header("X-API-Key"))
    }

    /// Require a scheme on every operation. One marked `public` opts out.
    pub fn security(mut self, scheme: impl Into<String>) -> Self {
        self.security.push(scheme.into());
        self
    }

    /// Document another router's routes under `prefix`, for one you serve
    /// behind a prefix some other way.
    pub fn nest(mut self, prefix: impl Into<String>, router: &Router) -> Self {
        self.nested.push((prefix.into(), router.clone()));
        self
    }

    /// Panic while writing the document if a route has no `#[api]`.
    ///
    /// On by default with the `strict` feature, which also makes `#[api]`
    /// refuse to compile a handler whose types have no schema.
    pub fn strict(mut self, on: bool) -> Self {
        self.strict = on;
        self
    }

    /// Change the finished document, for anything the settings above do
    /// not cover.
    pub fn map(mut self, f: impl Fn(&mut OpenApiSpec) + Send + Sync + 'static) -> Self {
        self.hooks.push(Arc::new(f));
        self
    }

    /// Write the document for `router`.
    ///
    /// # Panics
    ///
    /// In strict mode, when a route has no `#[api]`.
    pub fn document(&self, router: &Router) -> OpenApiSpec {
        let docs: HashMap<TypeId, &HandlerDoc> = inventory::iter::<HandlerDoc>
            .into_iter()
            .map(|d| ((d.handler)(), d))
            .collect();
        let mut spec = crate::builder::OpenApiBuilder::new("", "").build();
        spec.info = self.info.clone();
        let mut schemas = Schemas::new();
        let mut undocumented = Vec::new();

        let main = std::iter::once(("", router));
        let nested = self.nested.iter().map(|(p, r)| (p.as_str(), r));
        for (prefix, router) in main.chain(nested) {
            for info in router.route_info() {
                let doc = docs.get(&info.handler).copied();
                if doc.is_none() {
                    undocumented.push(format!("{} {}{}", info.method, prefix, info.path));
                }
                let (template, names) = path::template(prefix, &info.path);
                if let Some(op) = operation(info, doc, &names, &mut schemas) {
                    let item = spec.paths.entry(template).or_default();
                    if let Some(slot) = item.slot(&info.method) {
                        *slot = Some(op);
                    }
                }
            }
        }
        if self.strict && !undocumented.is_empty() {
            panic!("strict OpenAPI: no #[api] on {}", undocumented.join(", "));
        }

        unique_ids(&mut spec);
        schemas.finish(&mut spec);
        self.decorate(&mut spec);
        for hook in &self.hooks {
            hook(&mut spec);
        }
        spec
    }

    fn decorate(&self, spec: &mut OpenApiSpec) {
        if !self.servers.is_empty() {
            spec.servers = Some(self.servers.clone());
        }
        if !self.schemes.is_empty() {
            let c = spec.components.get_or_insert_with(Default::default);
            c.security_schemes = Some(self.schemes.clone());
        }
        if !self.security.is_empty() {
            let reqs = self.security.iter().map(|s| BTreeMap::from([(s.clone(), Vec::new())]));
            spec.security = Some(reqs.collect());
        }
        if !self.tags.is_empty() {
            spec.tags = Some(self.tags.clone());
        }
    }
}

fn operation(
    info: &RouteInfo,
    doc: Option<&HandlerDoc>,
    names: &[String],
    schemas: &mut Schemas,
) -> Option<Operation> {
    let mut op = Operation::default();
    let mut cx = DescribeCx {
        op: &mut op,
        schemas,
        path_names: names,
        hidden: false,
    };
    for n in names {
        cx.add_parameter(Parameter::path(n, Schema::string()));
    }
    match doc {
        Some(doc) => (doc.describe)(&mut cx),
        None => {
            info.inputs.iter().for_each(|i| coarse_input(&mut cx, *i));
            coarse_output(&mut cx, info.output);
        }
    }
    if cx.hidden {
        return None;
    }
    if op.responses.is_empty() {
        op.responses.insert("200".into(), Response::new("OK"));
    }
    if op.operation_id.is_none() {
        op.operation_id = Some(path::operation_id(info));
    }
    Some(op)
}

/// What the router alone says about an argument.
pub(crate) fn coarse_input(cx: &mut DescribeCx<'_>, input: Input) {
    use crate::describe::impls::{binary_body, multipart_body};
    let body = match input {
        Input::Json => RequestBody::json(Schema::any()),
        Input::Form => RequestBody::new("application/x-www-form-urlencoded", Schema::any()),
        Input::Text => RequestBody::new("text/plain", Schema::string()),
        Input::Bytes => binary_body(),
        Input::Multipart => multipart_body(),
        Input::WebSocket => {
            cx.add_response("101", Response::new("Switching to WebSocket"));
            return;
        }
        _ => return,
    };
    cx.set_request_body(body);
}

pub(crate) fn coarse_output(cx: &mut DescribeCx<'_>, output: Output) {
    match output {
        Output::Json => cx.add_response("200", ok_json(Schema::any())),
        _ => cx.add_response("200", Response::new("OK")),
    }
}

fn unique_ids(spec: &mut OpenApiSpec) {
    let mut seen = HashSet::new();
    for item in spec.paths.values_mut() {
        for op in item.operations_mut() {
            let Some(id) = op.operation_id.clone() else { continue };
            let mut candidate = id.clone();
            let mut n = 2;
            while !seen.insert(candidate.clone()) {
                candidate = format!("{id}_{n}");
                n += 1;
            }
            op.operation_id = Some(candidate);
        }
    }
}
