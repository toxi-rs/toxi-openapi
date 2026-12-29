# toxi-openapi

An OpenAPI 3.1 document written from your Toxi routes and handler types,
served with a docs page. You do not write the schema.

- Paths, methods and path parameters come from the router.
- Query parameters, request bodies and path parameter types come from the
  handler's arguments. Responses come from its return type.
- The doc comment on a handler becomes its summary and description.
- Your serde attributes are respected: `rename`, `rename_all`, `skip`,
  `flatten`, `default`, `skip_serializing_if`, and every enum tagging.

## Install

Through the facade:

```toml
[dependencies]
toxi = { version = "4", features = ["openapi"] }
schemars = "1"
```

Or on its own, next to `toxi-core`:

```toml
[dependencies]
toxi-openapi = "4"
schemars = "1"
```

`schemars` provides `#[derive(JsonSchema)]`, which reads your serde
attributes. If you would rather not add it, put
`use toxi::openapi::schemars;` (or `use toxi_openapi::schemars;`) at the
top of each module that derives it.

When the `openapi` feature is off, none of this is compiled and the router
records nothing.

## Quick start

```rust,no_run
use serde::{Deserialize, Serialize};
use toxi_core::{Json, Path, Result, Router, Server};
use toxi_openapi::{api, JsonSchema, OpenApiExt};

#[derive(Serialize, JsonSchema)]
struct User {
    id: u64,
    name: String,
}

#[derive(Deserialize, JsonSchema)]
struct NewUser {
    name: String,
}

/// Fetch a user
///
/// 404 when there is no such user.
#[api(tag = "users", response(404, "no such user"))]
async fn show(Path(id): Path<u64>) -> Result<Json<User>> {
    Ok(Json(User { id, name: "Ada".into() }))
}

/// Create a user
#[api(tag = "users", security = "bearer")]
async fn create(Json(new): Json<NewUser>) -> Result<Json<User>> {
    Ok(Json(User { id: 2, name: new.name }))
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut router = Router::new();
    router.get("/users/:id", show);
    router.post("/users", create);

    router
        .openapi("/openapi.json")
        .title("Users API")
        .version("1.0.0")
        .bearer_auth()
        .docs_ui("/docs");

    Server::new(router).listen("127.0.0.1:3000").await
}
```

The document is at `/openapi.json` and the docs page at `/docs`.

Call `openapi` after your other routes: the document is written from the
routes registered so far, when the statement ends.

## What comes from where

| In the handler | In the document |
|---|---|
| route `/users/:id` | path `/users/{id}`, a required `id` parameter |
| route `/files/*rest` | path `/files/{rest}` |
| `Path<u64>` | `id` typed as an integer |
| `Path<(String, u32)>` | parameters typed by position |
| `Path<MyStruct>` | parameters typed by field name |
| `Query<Page>` | one query parameter per field, required unless `Option` or `default` |
| `Json<T>` | an `application/json` body |
| `Form<T>` | an `application/x-www-form-urlencoded` body |
| `RawBody<String>` | a `text/plain` body |
| `RawBody<Bytes>`, `RawBody<Vec<u8>>` | an `application/octet-stream` body |
| `Multipart` | a `multipart/form-data` body, with the `multipart` feature |
| `WebSocketUpgrade` | a `101` response |
| `State<T>`, `Cookies`, `Trace`, `Request` | nothing |
| returns `Json<T>` | `200` with a JSON body |
| returns `Result<Json<T>>` | that, plus a `default` error response `{"error": "..."}` |
| returns `Response` | `200` with no body described |
| doc comment | first paragraph is the summary, the rest the description |
| function name | `operationId` |

Named types become `$ref`s into `components/schemas`. Request types follow
serde's deserialize rules and response types its serialize rules, so a
field with `#[serde(default)]` is optional in a request and one with
`skip_serializing_if` is optional in a response. When a type comes out
different each way, the response copy is named `{Name}Output`.

Handlers can return `Json<T>` or `Result<Json<T>>` directly; with the
`openapi` feature or without it.

## `#[api]`

`#[api]` is optional. Put it on a handler to get the doc comment, the
argument types and these options:

| Option | Does |
|---|---|
| `tag = "users"`, `tags("a", "b")` | group it |
| `operation_id = "getUser"` | replace the function name |
| `summary = "..."`, `description = "..."` | replace the doc comment |
| `response(404)` | add a response, described by its reason phrase |
| `response(404, "no such user")` | with your words |
| `response(409, "taken", body = Conflict)` | with a JSON body |
| `security = "bearer"`, `security("bearer", "api_key")` | require schemes |
| `public` | no security, whatever the document requires |
| `deprecated` | mark it |
| `hidden` | leave it out |
| `strict` | fail to compile if an argument or return type has no schema |

```rust
use toxi_core::{Json, Result};
use toxi_openapi::{api, JsonSchema};

#[derive(serde::Serialize, JsonSchema)]
struct Conflict {
    field: String,
}

/// Rename the account
#[api(tag = "account", response(409, "name taken", body = Conflict), deprecated)]
async fn rename(Json(name): Json<String>) -> Result<Json<String>> {
    Ok(Json(name))
}
```

A route without `#[api]` is still in the document, with what the router
knows on its own: its path parameters as strings, that it reads a JSON or
form body, that it returns JSON. A type without `JsonSchema` does not stop
the build either: its body is documented as any JSON. Turn on `strict`
(per handler, or the crate feature) to make both of those errors instead.

## Security

The names match what `toxi-auth` checks:

```rust
use toxi_core::Router;
use toxi_openapi::{OpenApiExt, SecurityScheme};

let mut router = Router::new();
router
    .openapi("/openapi.json")
    .bearer_auth()                // "bearer": Authorization: Bearer <jwt>
    .api_key_auth()               // "api_key": X-API-Key
    .security_scheme("session", SecurityScheme::api_key_cookie("sid"))
    .security("bearer");          // every operation, unless marked public
```

Then `#[api(security = "api_key")]` on a handler, or `#[api(public)]` to
opt one out of the document-wide `security`.

A custom extractor can say what it needs itself:

```rust
use toxi_core::{Error, FromRequest, Request, Result};
use toxi_openapi::{DescribeCx, OperationInput};

struct ApiKey(String);

impl FromRequest for ApiKey {
    async fn from_request(req: &mut Request) -> Result<Self> {
        req.headers()
            .get("x-api-key")
            .and_then(|v| v.to_str().ok())
            .map(|v| ApiKey(v.to_string()))
            .ok_or_else(|| Error::Unauthorized("no key".into()))
    }
}

impl OperationInput for ApiKey {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.add_security("api_key");
    }
}
```

## The docs page

`docs_ui(path)` serves RapiDoc. With the default `vendored-ui` feature it
comes from your binary, so the page works offline. Swagger UI and Scalar
load from `cdn.jsdelivr.net` at a pinned version:

```rust
use toxi_core::Router;
use toxi_openapi::{OpenApiExt, Ui};

let mut router = Router::new();
router.openapi("/openapi.json").ui(Ui::SwaggerUi).docs_ui("/docs");
```

The page and the document are public. To put them behind auth, write the
document yourself and serve it from your own handler, as below.

## More settings

Everything else goes on the same chain: `description`, `server`, `tag`
(a tag with a description), `nest` and `map`.

```rust
use toxi_core::Router;
use toxi_openapi::OpenApiExt;

let mut admin = Router::new();
let mut router = Router::new();
router
    .openapi("/openapi.json")
    .description("Everything about users.")
    .server("https://api.example.com")
    .tag("users", "People with accounts")
    // routes of a router you serve under /admin some other way
    .nest("/admin", &admin)
    // anything else, on the finished document
    .map(|spec| spec.info.title.push_str(" (beta)"));
```

To get the document without serving it, for a test or to write it to a
file, use `OpenApi` directly:

```rust
use toxi_core::Router;
use toxi_openapi::OpenApi;

let router = Router::new();
let spec = OpenApi::new("Users API", "1.0.0").document(&router);
let json: String = spec.to_json();
assert!(json.contains("\"openapi\": \"3.1.0\""));
```

Maps in the document are sorted, so the output is the same on every run
and a committed copy diffs cleanly.

## Writing a document by hand

`OpenApiBuilder` and the types in `spec` are still here:

```rust
use toxi_openapi::{get_operation, OpenApiBuilder, Parameter, PathItem, Response, Schema};

let spec = OpenApiBuilder::new("Users API", "1.0.0")
    .path(
        "/users/{id}",
        PathItem::default().with_get(
            get_operation("Fetch a user")
                .add_parameter(Parameter::path("id", Schema::integer()))
                .add_response("200", Response::json("the user", Schema::reference("User"))),
        ),
    )
    .build();

let json = serde_json::to_value(&spec).unwrap();
assert_eq!(json["paths"]["/users/{id}"]["get"]["parameters"][0]["in"], "path");
```

`Schema` reads back exactly what it wrote, including keywords it has no
variant for, which are kept as JSON in `Schema::Json`. `Schema::of::<T>()`
gives the schema of any `JsonSchema` type.

`with_auto_docs(spec)` serves a hand-written document at `/openapi.json`
with Swagger UI at `/api/docs`.

## Feature flags

| Feature | Default | Does |
|---|---|---|
| `vendored-ui` | yes | serve RapiDoc from the binary instead of a CDN |
| `multipart` | no | describe `Multipart` bodies |
| `strict` | no | every `#[api]` type needs a schema, every route needs `#[api]` |

More in [docs/](docs/README.md).

[Docs](https://rust-toxi.dev/docs/toxi-openapi) ·
[Repo](https://github.com/toxi-rs/toxi-openapi) ·
[Changelog](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)
