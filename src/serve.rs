//! Serving the document: [`AutoDocs`] and [`generate_docs_html`].

use crate::spec::OpenApiSpec;

/// Mounts a document's two endpoints on a router.
///
/// Implemented for [`toxi_core::Router`].
pub trait AutoDocs {
    /// Add `GET /openapi.json` and `GET /api/docs`.
    ///
    /// Both bodies are rendered once here and served as shared bytes, so
    /// a hit on either serializes nothing. The spec is taken by value and
    /// not kept: changing the document afterwards means building another
    /// router. The two paths are fixed.
    ///
    /// ```rust
    /// use toxi_core::Router;
    /// use toxi_openapi::{AutoDocs, OpenApiBuilder};
    ///
    /// let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
    /// let _router = Router::new().with_auto_docs(spec);
    /// ```
    fn with_auto_docs(self, spec: OpenApiSpec) -> Self;
}

impl AutoDocs for toxi_core::Router {
    fn with_auto_docs(mut self, spec: OpenApiSpec) -> Self {
        // Render once at mount: the spec never changes per request, so
        // cloning the whole document and re-serializing on every docs hit
        // is pure waste. Both payloads are shared as immutable byte strings
        // and served without further serialization.
        let rendered_json = std::sync::Arc::new(
            bytes::Bytes::from(
                serde_json::to_vec(&spec).unwrap_or_else(|_| b"{}".to_vec()),
            ),
        );
        let rendered_docs =
            std::sync::Arc::new(bytes::Bytes::from(generate_docs_html(&spec)));

        let spec_json = rendered_json.clone();
        self.get("/openapi.json", move || {
            let spec_json = spec_json.clone();
            async move { json_bytes_response(&spec_json, "application/json") }
        });

        let spec_docs = rendered_docs;
        self.get("/api/docs", move || {
            let spec_docs = spec_docs.clone();
            async move { html_bytes_response(&spec_docs) }
        });

        self
    }
}

/// Serve pre-serialized bytes with a JSON content type.
fn json_bytes_response(body: &bytes::Bytes, content_type: &'static str) -> toxi_core::ToxiResponse {
    let res = http::Response::builder()
        .header(http::header::CONTENT_TYPE, content_type)
        .body(toxi_core::types::Body::from(body.clone()))
        .expect("static docs response builds");
    toxi_core::ToxiResponse::new(res)
}

/// Serve pre-rendered HTML bytes.
fn html_bytes_response(body: &bytes::Bytes) -> toxi_core::ToxiResponse {
    json_bytes_response(body, "text/html")
}

/// The Swagger UI page for a document.
///
/// Loads `swagger-ui-dist@5` from `cdn.jsdelivr.net` and embeds the spec
/// inline as a JavaScript object, so the UI makes no request back for it.
/// The page therefore needs the public internet to render, and the spec is
/// in the HTML as well as at `/openapi.json`.
///
/// The title is HTML escaped and `</script>` inside the embedded JSON is
/// neutralised before the page is built.
///
/// ```rust
/// use toxi_openapi::{generate_docs_html, OpenApiBuilder};
///
/// let spec = OpenApiBuilder::new("Users API", "1.0.0").build();
/// let html = generate_docs_html(&spec);
///
/// assert!(html.contains("<title>Users API - API Documentation</title>"));
/// assert!(html.contains("swagger-ui-dist@5"));
/// ```
pub fn generate_docs_html(spec: &OpenApiSpec) -> String {
    let spec_json = serde_json::to_string_pretty(spec).unwrap_or_else(|_| "{}".to_string());
    let safe_title = html_escape(&spec.info.title);
    let safe_spec_json = spec_json.replace("</script>", "<\\/script>");
    
    format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} - API Documentation</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
    <script>
        const spec = {};
        SwaggerUIBundle({{
            spec: spec,
            dom_id: '#swagger-ui',
            deepLinking: true,
            presets: [
                SwaggerUIBundle.presets.apis,
                SwaggerUIBundle.SwaggerUIStandalonePreset
            ],
        }});
    </script>
</body>
</html>"#, safe_title, safe_spec_json)
}

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
