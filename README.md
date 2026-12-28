# toxi-openapi

Describe your API as an OpenAPI 3.1 document in Rust and serve it, with a
Swagger UI page, from a Toxi router.

You write the document yourself with a builder. Nothing is read from your
routes, so keep the document in step with your handlers.

## Install

```toml
[dependencies]
toxi-openapi = "4"
```

Or through the facade:

```toml
toxi = { version = "4", features = ["openapi"] }
```

## Quick start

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

This serves your API on port 3000, the document at `/openapi.json` and
Swagger UI at `/api/docs`.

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

The constructors are `string`, `integer`, `number`, `boolean`, `object` and
`array`. For `$ref`, `oneOf`, `anyOf`, `enum`, `format` or a `required`
list, write the JSON by hand and serve it as a file.

`Schema` is for writing documents. To read one, use `serde_json::Value`.

### Schemas from Rust types

`ToSchema` gives the schema for common types:

```rust
use toxi_openapi::{Schema, ToSchema};

assert!(matches!(<String as ToSchema>::schema(), Schema::Simple { .. }));
assert!(matches!(<Vec<i32> as ToSchema>::schema(), Schema::Array { .. }));
```

| Type | Schema |
|---|---|
| `String` | `{"type":"string"}` |
| `bool` | `{"type":"boolean"}` |
| `i32`, `i64`, `u32`, `u64` | `{"type":"integer"}` |
| `f32`, `f64` | `{"type":"number"}` |
| `Vec<T>` where `T: ToSchema` | `{"type":"array","items":...}` |

Implement `ToSchema` for your own types, or build their schema with
`Schema::object`.

## Describing operations

`get_operation(summary)` and `post_operation(summary)` start an operation.
Chain the rest.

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

A request body:

```rust
use toxi_openapi::{post_operation, RequestBody, Response, Schema};

let op = post_operation("Create a user")
    .with_request_body(RequestBody::json(Schema::string()).with_description("the user"))
    .add_response("201", Response::new("created"));

let json = serde_json::to_value(&op).unwrap();
assert!(json.get("requestBody").is_some());
assert_eq!(json["requestBody"]["content"]["application/json"]["schema"]["type"], "string");
```

Things to know:

- `PathItem` holds `get`, `post`, `put` and `delete`.
- Give every operation at least one response. OpenAPI requires it.
- `Parameter::path` is required. Other parameters are optional unless you
  call `.required(true)`.
- `RequestBody::json` is required unless you call `.required(false)`.
- Adding the same status twice keeps the last one.
- Path order in the JSON output can change between runs. Sort it if you
  commit the file.

## The document

`OpenApiBuilder::new(title, version)` starts a document with
`"openapi": "3.1.0"`. Empty optional fields are left out of the JSON.

```rust
use toxi_openapi::OpenApiBuilder;

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let json = serde_json::to_value(&spec).unwrap();

assert_eq!(json["openapi"], "3.1.0");
assert_eq!(json["info"]["title"], "Users API");
assert!(json.get("servers").is_none());
```

To get pretty-printed JSON, call `to_json` on the builder before `build()`:

```rust
use toxi_openapi::OpenApiBuilder;

let builder = OpenApiBuilder::new("Users API", "1.0.0").description("pretty printed");
let text = builder.to_json().unwrap();
assert!(text.contains("\"title\": \"Users API\""));

let spec = builder.build();
assert_eq!(spec.info.version, "1.0.0");
```

To add shared schemas, set `spec.components` on the built value.

## Serving it

`with_auto_docs` adds two routes to a router:

| Route | Serves |
|---|---|
| `GET /openapi.json` | the document |
| `GET /api/docs` | Swagger UI |

```rust
use toxi_core::Router;
use toxi_openapi::{AutoDocs, OpenApiBuilder};

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let _router = Router::new().with_auto_docs(spec);
```

To use other paths, or put the docs behind auth, serve them yourself:
`generate_docs_html(&spec)` returns the page and `serde_json::to_vec(&spec)`
the document.

```rust
use toxi_openapi::{generate_docs_html, OpenApiBuilder};

let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
let html = generate_docs_html(&spec);

assert!(html.contains("<title>Users API - API Documentation</title>"));
```

The page loads Swagger UI from `cdn.jsdelivr.net`, so the browser needs
internet access. It also embeds the whole document, so leave out anything
you would not publish.

## Feature flags

None. Everything is always available.

[Docs](https://rust-toxi.dev/docs/toxi-openapi) ·
[Repo](https://github.com/toxi-rs/toxi-openapi) ·
[Changelog](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)
