// A users-and-posts API with a bit of everything, shared by the tests.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use toxi_core::{
    Error, Form, FromRequest, Json, Path, Query, RawBody, Request, Response, Result, Router, State,
};
use toxi_openapi::{api, DescribeCx, JsonSchema, OpenApiExt, OperationInput, Ui};

#[derive(Clone)]
pub struct AppState {
    pub name: &'static str,
}

/// A user of the service.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: u64,
    /// Shown to other users.
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip)]
    pub password_hash: String,
    #[serde(flatten)]
    pub audit: Audit,
}

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Audit {
    pub created_at: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct NewUser {
    #[serde(rename = "name")]
    pub display_name: String,
    #[serde(default)]
    pub email: Option<String>,
    pub role: Role,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    ReadOnly,
}

#[derive(Deserialize, JsonSchema)]
pub struct Page {
    /// Starts at 1.
    pub page: u32,
    pub per_page: Option<u32>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Shape {
    Circle { radius: f64 },
    Square { side: f64 },
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "data")]
pub enum Event {
    Created(User),
    Deleted { id: u64 },
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
pub enum IdOrName {
    Id(u64),
    Name(String),
}

#[derive(Deserialize, JsonSchema)]
pub struct CommentPath {
    pub post_id: u64,
    pub id: u64,
}

#[derive(Deserialize, JsonSchema)]
pub struct Signup {
    pub email: String,
}

#[derive(Serialize, JsonSchema)]
pub struct Conflict {
    pub field: String,
}

// no JsonSchema on purpose
#[derive(Serialize, Deserialize)]
pub struct Opaque {
    pub anything: String,
}

/// An API key in `x-api-key`, as a custom extractor.
pub struct ApiKey(pub String);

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

fn user(id: u64) -> User {
    User {
        id,
        display_name: "Ada".into(),
        email: None,
        password_hash: String::new(),
        audit: Audit {
            created_at: "now".into(),
        },
    }
}

/// List users
///
/// A page at a time, newest first.
#[api(tag = "users")]
pub async fn list_users(State(_s): State<AppState>, Query(_p): Query<Page>) -> Json<Vec<User>> {
    Json(vec![user(1)])
}

/// Create a user
#[api(tag = "users", response(201, "created", body = User), response(409, "name taken", body = Conflict))]
pub async fn create_user(Json(_new): Json<NewUser>) -> Result<Json<User>> {
    Ok(Json(user(2)))
}

/// Fetch a user
#[api(tag = "users", operation_id = "getUser", response(404, "no such user"), security = "bearer")]
pub async fn get_user(Path(id): Path<u64>) -> Result<Json<User>> {
    Ok(Json(user(id)))
}

/// Upload an avatar
#[api(tag = "users", security = "bearer")]
pub async fn put_avatar(Path(_id): Path<u64>, RawBody(_b): RawBody<bytes::Bytes>) -> Response {
    Response::text("ok")
}

/// Edit a comment
#[api(tag = "posts", deprecated)]
pub async fn edit_comment(Path(_p): Path<CommentPath>, Json(_s): Json<Shape>) -> Json<Event> {
    Json(Event::Deleted { id: 1 })
}

/// Look someone up
#[api(tag = "users")]
pub async fn lookup(Path((_a, _b)): Path<(String, u32)>) -> Json<IdOrName> {
    Json(IdOrName::Id(1))
}

/// Sign up
#[api(public)]
pub async fn signup(Form(_f): Form<Signup>) -> Response {
    Response::text("ok")
}

/// Has no schema, still listed
#[api]
pub async fn opaque(Json(_o): Json<Opaque>) -> Result<Json<Opaque>> {
    Ok(Json(Opaque {
        anything: String::new(),
    }))
}

/// Keyed
#[api(tag = "admin")]
pub async fn keyed(_key: ApiKey, RawBody(_t): RawBody<String>) -> Response {
    Response::text("ok")
}

#[api(hidden)]
pub async fn secret() -> Response {
    Response::text("hidden")
}

// no #[api] at all
pub async fn logout(Json(_o): Json<Opaque>) -> Response {
    Response::text("bye")
}

pub async fn health() -> Json<&'static str> {
    Json("ok")
}

pub async fn raw(_req: Request) -> Response {
    Response::text("raw")
}

pub fn admin() -> Router {
    let mut admin = Router::new();
    admin.post("/keys", keyed);
    admin
}

/// The routes without the docs.
pub fn routes() -> Router {
    let mut router = Router::new();
    router.with_state(AppState { name: "test" });
    router.get("/users", list_users);
    router.post("/users", create_user);
    router.get("/users/:id", get_user);
    router.put("/users/:id/avatar", put_avatar);
    router.patch("/posts/:post_id/comments/:id", edit_comment);
    router.get("/lookup/:name/:n", lookup);
    router.post("/signup", signup);
    router.post("/opaque", opaque);
    router.get("/secret", secret);
    router.delete("/session", logout);
    router.get("/health", health);
    router.get("/files/*rest", raw);
    router
}

/// The routes with the docs mounted.
pub fn app(ui: Ui) -> Router {
    let mut router = routes();
    let admin = admin();
    router
        .openapi("/openapi.json")
        .title("Users API")
        .version("2.1.0")
        .description("Users, posts and comments.")
        .server("https://api.example.com")
        .tag("users", "People with accounts")
        .bearer_auth()
        .api_key_auth()
        .security("bearer")
        .nest("/admin", &admin)
        .ui(ui)
        .docs_ui("/docs");
    router
}

pub async fn get(router: &Router, path: &str) -> (u16, String, String) {
    use toxi_core::BodyExt;
    let req = http::Request::get(path).body(toxi_core::Body::empty()).unwrap();
    let res = router.handle(req).await.expect("handled").0;
    let status = res.status().as_u16();
    let ct = res
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, ct, String::from_utf8_lossy(&body).into_owned())
}
