# Recipes

## Require a token everywhere but login

```rust
use toxi_core::{Json, Router};
use toxi_openapi::{api, OpenApiExt};

/// Log in
#[api(public)]
async fn login(Json(_creds): Json<String>) -> Json<String> {
    Json("token".into())
}

/// Who am I
#[api]
async fn me() -> Json<String> {
    Json("ada".into())
}

let mut router = Router::new();
router.post("/login", login);
router.get("/me", me);
router.openapi("/openapi.json").bearer_auth().security("bearer");
```

## Write the document to a file

Commit it, and a review shows every API change:

```rust,no_run
use toxi_core::Router;
use toxi_openapi::OpenApi;

fn routes() -> Router {
    Router::new()
}

let spec = OpenApi::new("Users API", "1.0.0").document(&routes());
std::fs::write("openapi.json", spec.to_json()).unwrap();
```

## Check it in a test

```rust
use toxi_core::{Json, Path, Router};
use toxi_openapi::OpenApi;

async fn show(Path(id): Path<u64>) -> Json<u64> {
    Json(id)
}

let mut router = Router::new();
router.get("/items/:id", show);

let spec = OpenApi::new("Items", "1").document(&router);
let op = spec.paths["/items/{id}"].get.as_ref().unwrap();
assert_eq!(op.parameters.as_ref().unwrap()[0].name, "id");
```

## Add a header parameter from an extractor

```rust
use toxi_core::{Error, FromRequest, Request, Result};
use toxi_openapi::{DescribeCx, OperationInput, Parameter, Schema};

struct Tenant(String);

impl FromRequest for Tenant {
    async fn from_request(req: &mut Request) -> Result<Self> {
        req.headers()
            .get("x-tenant")
            .and_then(|v| v.to_str().ok())
            .map(|v| Tenant(v.to_string()))
            .ok_or_else(|| Error::BadRequest("no tenant".into()))
    }
}

impl OperationInput for Tenant {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.add_parameter(Parameter::header("x-tenant", Schema::string()).required(true));
    }
}
```

## Describe a response type that is not JSON

```rust
use toxi_core::{Response, ToxiResponse};
use toxi_openapi::{api, DescribeCx, OperationOutput, Schema};

struct Csv(String);

impl OperationOutput for Csv {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.add_response("200", toxi_openapi::Response::with_content("CSV", "text/csv", Schema::string()));
    }
}

impl toxi_core::router::IntoHandlerResult for Csv {
    fn into_handler_result(self) -> toxi_core::Result<ToxiResponse> {
        Ok(Response::text(self.0))
    }
}

/// Export
#[api]
async fn export() -> Csv {
    Csv("a,b\n".into())
}
```
