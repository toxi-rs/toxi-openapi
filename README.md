# toxi-openapi

Build an OpenAPI 3.0 document by hand and serve it, with Swagger UI, from a
Toxi router.

```toml
[dependencies]
toxi-openapi = "4"
```

Through the facade it is the `openapi` feature, which is new in 4.0.0 and
in `full`. Before that the crate was an optional dependency no feature
turned on, so it could not be reached through the facade at all.

```rust
use toxi_core::{Request, Result, Router, Server};
use toxi_openapi::{get_operation, AutoDocs, OpenApiBuilder, Parameter, PathItem, Response, Schema};

async fn list_users(_req: Request) -> Result<toxi_core::Response> {
    Ok(toxi_core::Response::json([] as [String; 0]))
}

#[tokio::main]
async fn main() -> Result<()> {
    let op = get_operation("List users")
        .add_parameter(Parameter::query("page", Schema::integer()))
        .add_response("200", Response::json("ok", Schema::array(Schema::string())));
    let spec = OpenApiBuilder::new("My API", "1.0.0")
        .path("/users", PathItem::default().with_get(op))
        .build();
    let mut router = Router::new();
    router.get("/users", list_users);
    let router = router.with_auto_docs(spec);
    Server::new(router).listen("127.0.0.1:3000").await
}
```

`with_auto_docs` serves the document at `GET /openapi.json` and the UI at
`GET /api/docs`. Both are rendered once at mount and served as bytes, so a
docs hit does not re-serialise anything.

## The spec is written by hand

Nothing is read off your routes and there is no `#[derive(ToSchema)]`. You
write a `PathItem` per path with its operations, parameters, request bodies
and responses, and `ToSchema` is implemented for the primitives and `Vec<T>`
so you can build the rest with `Schema::object`, `Schema::array` and
friends. Keeping the document in step with the router is on you.

4.0.0 is the first version of this crate that builds against a current
toxi-core. 3.1.1 did not compile against toxi-core 3.2.x at all.

[Docs](https://rust-toxi.dev/docs/toxi-openapi) ·
[Repo](https://github.com/toxi-rs/toxi-openapi) ·
[Changelog](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)
