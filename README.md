# toxi-openapi

Write an OpenAPI document by hand and serve it, with Swagger UI, from a
Toxi router.

```toml
[dependencies]
toxi-openapi = "4"
```

Through the facade it is the `openapi` feature, which is new in 4.0.0 and
in `full`.

```rust,no_run
use toxi_core::{Request, Result, Router, Server};
use toxi_openapi::{
    get_operation, post_operation, AutoDocs, OpenApiBuilder, Parameter, PathItem,
    RequestBody, Response, Schema,
};

async fn list_users(_req: Request) -> Result<toxi_core::Response> {
    Ok(toxi_core::Response::json([] as [String; 0]))
}

async fn create_user(_req: Request) -> Result<toxi_core::Response> {
    Ok(toxi_core::Response::json(serde_json::json!({ "id": 1 })))
}

#[tokio::main]
async fn main() -> Result<()> {
    let spec = OpenApiBuilder::new("Users API", "1.0.0")
        .description("Everything about users")
        .server("https://api.example.com", Some("production".to_string()))
        .path(
            "/users",
            PathItem::default()
                .with_get(
                    get_operation("List users")
                        .add_tag("users")
                        .add_parameter(Parameter::query("page", Schema::integer()))
                        .add_response("200", Response::json("a page of users", Schema::array(Schema::string()))),
                )
                .with_post(
                    post_operation("Create a user")
                        .add_tag("users")
                        .with_request_body(RequestBody::json(Schema::string()))
                        .add_response("201", Response::new("created"))
                        .add_response("400", Response::new("bad input")),
                ),
        )
        .build();

    let mut router = Router::new();
    router.get("/users", list_users);
    router.post("/users", create_user);

    Server::new(router.with_auto_docs(spec))
        .listen("127.0.0.1:3000")
        .await
}
```

## Nothing is read off your routes

There is no `#[derive(ToSchema)]`, no attribute macro, and no inspection of
the router. The document is a value you build, and keeping it in step with
the handlers is your job. What the crate gives you is the types, a builder
that is pleasant to write, and the two endpoints.

What **is** inferred is one thing: the `ToSchema` trait resolves a `Schema`
for a handful of Rust types.

```rust
use toxi_openapi::{Schema, ToSchema};

assert!(matches!(<String as ToSchema>::schema(), Schema::Simple { .. }));
assert!(matches!(<Vec<i32> as ToSchema>::schema(), Schema::Array { .. }));
```

| Implemented for | Gives |
|---|---|
| `String` | `{"type":"string"}` |
| `bool` | `{"type":"boolean"}` |
| `i32`, `i64`, `u32`, `u64` | `{"type":"integer"}` |
| `f32`, `f64` | `{"type":"number"}` |
| `Vec<T> where T: ToSchema` | `{"type":"array","items":...}` |

Not implemented for `&str`, the smaller and the pointer sized integers,
`Option<T>`, maps, or any type of yours. Implement it yourself where you
want it, or build the schema directly with `Schema::object`.

## Building schemas

```rust
use std::collections::HashMap;
use toxi_openapi::Schema;

let user = Schema::object(HashMap::from([
    ("id".to_string(), Schema::integer()),
    ("name".to_string(), Schema::string()),
    ("tags".to_string(), Schema::array(Schema::string())),
]));

let json = serde_json::to_value(&user).unwrap();
assert_eq!(json["type"], "object");
assert_eq!(json["properties"]["tags"]["items"]["type"], "string");
```

Five constructors, `string`, `integer`, `number`, `boolean`, and the two
composites `object` and `array`. There is no `null`, no enum, no
`oneOf`/`anyOf`, no `format`, no `required` list on an object and no
`$ref`. If you need those, write the JSON yourself and serve it as a file;
these types do not model them.

`Schema` serializes to the OpenAPI shape and does not round-trip back:
reading a document into a `Schema` collapses an object or an array to its
type name, because the enum is `untagged` and the scalar arm matches first.
Build specs with these types, read specs with `serde_json::Value`.

## The document

| Type | |
|---|---|
| `OpenApiSpec` | the whole document: `openapi`, `info`, `paths`, `components`, `servers` |
| `Info` | `title`, `version`, optional `description` |
| `Server` | `url`, optional `description` |
| `PathItem` | `get`, `post`, `put`, `delete` |
| `Operation` | `summary`, `description`, `tags`, `parameters`, `requestBody`, `responses` |
| `Parameter` | `name`, `in`, `description`, `required`, `schema` |
| `RequestBody` | `description`, `required`, `content` |
| `Response` | `description`, optional `content` |
| `MediaType` | a `schema` under a media type key |
| `Components` | a map of named schemas |

`OpenApiBuilder::new` stamps `"openapi": "3.1.0"`.

```rust
use toxi_openapi::OpenApiBuilder;

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let json = serde_json::to_value(&spec).unwrap();

assert_eq!(json["openapi"], "3.1.0");
assert_eq!(json["info"]["title"], "Users API");
// empty options are left out rather than written as null
assert!(json.get("components").is_none());
assert!(json.get("servers").is_none());
```

Things to know while you write one:

- **`PathItem` carries four methods.** `get`, `post`, `put` and `delete`.
  There is no `patch`, `head`, `options` or `trace`, so a router with those
  routes has operations the document cannot name.
- **`Operation::responses` is always serialized,** even when it is empty,
  and an operation with no responses is not a valid OpenAPI operation. Give
  every one at least a `200`.
- **`Parameter::path` sets `required: true`;** the other three constructors
  leave `required` unset, which a reader takes as false. Call `.required(true)`
  on a query or header parameter that is mandatory.
- **`RequestBody::json` sets `required: true`.** Call `.required(false)` to
  change it.
- **`paths` is a `HashMap`,** so the key order in the serialized JSON
  differs between runs. It does not matter to a reader, and it does matter
  if you commit the output to a repository: sort it yourself before writing
  the file.
- **`components` has no builder method.** Set `spec.components` on the
  value `build()` returns if you want one.
- **`to_json` is on the builder, not the spec,** and borrows it, so call it
  before `build()` consumes the builder.

```rust
use toxi_openapi::OpenApiBuilder;

let builder = OpenApiBuilder::new("Users API", "1.0.0").description("pretty printed");
let text = builder.to_json().unwrap();
assert!(text.contains("\"title\": \"Users API\""));

let spec = builder.build();   // and the value afterwards
assert_eq!(spec.info.version, "1.0.0");
```

### Operations

`get_operation(summary)` and `post_operation(summary)` both return an
`Operation` with the summary set and everything else empty; the name says
which one you meant and nothing in the value differs. Build the rest with
the chaining methods.

```rust
use toxi_openapi::{get_operation, Parameter, Response, Schema};

let op = get_operation("Fetch a user")
    .with_description("By id. 404 when there is no such user.")
    .add_tag("users")
    .add_parameter(Parameter::path("id", Schema::integer()))
    .add_parameter(Parameter::query("expand", Schema::string()).required(false))
    .add_response("200", Response::json("the user", Schema::string()))
    .add_response("404", Response::new("no such user"));

let json = serde_json::to_value(&op).unwrap();
assert_eq!(json["parameters"][0]["in"], "path");
assert_eq!(json["parameters"][0]["required"], true);
assert!(json["responses"]["404"].get("content").is_none());
```

`add_response` inserts into a map keyed by the status string, so calling it
twice with `"200"` keeps the second.

A request body serializes under `requestBody`, the name OpenAPI uses, so
Swagger UI and the generators find it:

```rust
use toxi_openapi::{post_operation, RequestBody, Response, Schema};

let op = post_operation("Create a user")
    .with_request_body(RequestBody::json(Schema::string()).with_description("the user"))
    .add_response("201", Response::new("created"));

let json = serde_json::to_value(&op).unwrap();
assert!(json.get("requestBody").is_some());
assert_eq!(json["requestBody"]["content"]["application/json"]["schema"]["type"], "string");
```

## Serving it

`AutoDocs` is implemented for `toxi_core::Router` and adds two routes:

| Route | Serves |
|---|---|
| `GET /openapi.json` | the document, `application/json` |
| `GET /api/docs` | Swagger UI, `text/html` |

```rust
use toxi_core::Router;
use toxi_openapi::{AutoDocs, OpenApiBuilder};

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let _router = Router::new().with_auto_docs(spec);
```

Both payloads are rendered once when `with_auto_docs` is called and served
as shared bytes afterwards, so a hit on either serializes nothing. The spec
is taken by value and the router does not keep it: change the document
after this and you are building a new router.

The paths are fixed. If you want the UI somewhere else, or behind auth,
serve the two bodies yourself: `generate_docs_html(&spec)` returns the HTML
page and `serde_json::to_vec(&spec)` the document.

### The Swagger UI page

```rust
use toxi_openapi::{generate_docs_html, OpenApiBuilder};

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let html = generate_docs_html(&spec);

assert!(html.contains("<title>Users API - API Documentation</title>"));
assert!(html.contains("swagger-ui-dist@5"));
```

The page loads `swagger-ui-dist@5` from `cdn.jsdelivr.net` and embeds the
spec inline as a JavaScript object, so the UI makes no request back for it.
Two consequences worth knowing: the page needs the public internet to
render, and your spec is in the HTML as well as at `/openapi.json`, so
anything you would not publish does not belong in either. The title is HTML
escaped and `</script>` inside the embedded JSON is neutralised before the
page is built.

```rust
use toxi_openapi::{generate_docs_html, OpenApiBuilder};

let spec = OpenApiBuilder::new("<script>alert(1)</script>", "1.0.0").build();
let html = generate_docs_html(&spec);

assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
```

## 4.0.0

A request body serializes under `requestBody`, which is the name OpenAPI
uses and the one every reader looks for. The crate builds against
toxi-core 4. See [CHANGELOG.md](CHANGELOG.md).

[Docs](https://rust-toxi.dev/docs/toxi-openapi) ·
[Repo](https://github.com/toxi-rs/toxi-openapi) ·
[Changelog](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)
