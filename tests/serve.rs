// The docs page and its assets.
// the shared app has an untyped handler on purpose, which strict refuses
#![cfg(not(feature = "strict"))]
mod common;

use toxi_core::Router;
use toxi_openapi::{OpenApi, OpenApiExt, Ui};

#[tokio::test]
async fn rapidoc_is_served_from_the_binary() {
    let router = common::app(Ui::RapiDoc);
    let (status, ct, html) = common::get(&router, "/docs").await;
    assert_eq!(status, 200);
    assert!(ct.starts_with("text/html"));
    assert!(html.contains("spec-url=\"/openapi.json\""));
    assert!(html.contains("<title>Users API</title>"));
    assert!(html.contains("src=\"/docs/rapidoc-min.js\""));
    assert!(!html.contains("cdn.jsdelivr.net"));

    let (status, ct, js) = common::get(&router, "/docs/rapidoc-min.js").await;
    assert_eq!(status, 200);
    assert_eq!(ct, "text/javascript");
    assert!(js.starts_with("/*! RapiDoc 9.3.8"));
}

#[tokio::test]
async fn swagger_and_scalar_load_from_the_cdn() {
    for (ui, needle) in [(Ui::SwaggerUi, "swagger-ui-dist@5.17.14"), (Ui::Scalar, "@scalar/api-reference@1.25.0")] {
        let router = common::app(ui);
        let (status, _, html) = common::get(&router, "/docs").await;
        assert_eq!(status, 200);
        assert!(html.contains(needle), "{ui:?}");
        assert!(html.contains("/openapi.json"));
    }
}

#[tokio::test]
async fn without_docs_ui_only_the_document_is_added() {
    let mut router = common::routes();
    router.openapi("/spec.json");
    assert_eq!(common::get(&router, "/spec.json").await.0, 200);
    assert!(router.handle(http::Request::get("/docs").body(toxi_core::Body::empty()).unwrap()).await.is_err());
}

#[test]
fn the_same_settings_write_the_same_document_without_serving() {
    let router = common::routes();
    let a = OpenApi::new("A", "1").bearer_auth().document(&router);
    let b = OpenApi::new("A", "1").bearer_auth().document(&router);
    assert_eq!(a, b);
    assert_eq!(a.paths.len(), router_paths(&router));
}

fn router_paths(router: &Router) -> usize {
    let mut paths: Vec<_> = router
        .route_info()
        .iter()
        .filter(|r| r.path != "/secret")
        .map(|r| r.path.clone())
        .collect();
    paths.sort();
    paths.dedup();
    paths.len()
}

#[test]
#[should_panic(expected = "no #[api] on")]
fn strict_names_the_undocumented_routes() {
    OpenApi::new("A", "1").strict(true).document(&common::routes());
}

#[test]
fn map_can_change_anything() {
    let spec = OpenApi::new("A", "1")
        .map(|spec| spec.info.description = Some("patched".into()))
        .document(&common::routes());
    assert_eq!(spec.info.description.as_deref(), Some("patched"));
}
