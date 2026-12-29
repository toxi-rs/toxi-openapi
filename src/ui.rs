//! The docs page: [`Ui`].

/// Which docs page to serve.
///
/// RapiDoc is the default and, with the `vendored-ui` feature (on by
/// default), is served from your binary, so the page works with no
/// internet. Swagger UI and Scalar load from `cdn.jsdelivr.net` at a pinned
/// version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ui {
    /// RapiDoc 9.3.8.
    #[default]
    RapiDoc,
    /// Swagger UI 5.17.14, from the CDN.
    SwaggerUi,
    /// Scalar API Reference 1.25.0, from the CDN.
    Scalar,
}

/// RapiDoc, MIT licensed. The licence sits next to it in `assets/`.
#[cfg(feature = "vendored-ui")]
pub(crate) const RAPIDOC_JS: &[u8] = include_bytes!("../assets/rapidoc-min.js");

const RAPIDOC_CDN: &str = "https://cdn.jsdelivr.net/npm/rapidoc@9.3.8/dist/rapidoc-min.js";
const SWAGGER_CDN: &str = "https://cdn.jsdelivr.net/npm/swagger-ui-dist@5.17.14";
const SCALAR_CDN: &str = "https://cdn.jsdelivr.net/npm/@scalar/api-reference@1.25.0";

/// Where the page loads RapiDoc from, given the page's own path.
pub(crate) fn rapidoc_asset(ui_path: &str) -> Option<String> {
    cfg!(feature = "vendored-ui").then(|| format!("{}/rapidoc-min.js", ui_path.trim_end_matches('/')))
}

/// The page HTML.
pub(crate) fn page(ui: Ui, title: &str, spec_url: &str, ui_path: &str) -> String {
    let title = escape(title);
    let url = escape(spec_url);
    let body = match ui {
        Ui::RapiDoc => {
            let src = rapidoc_asset(ui_path).unwrap_or_else(|| RAPIDOC_CDN.to_string());
            format!(
                r#"<script type="module" src="{src}"></script>
<rapi-doc spec-url="{url}" render-style="read" show-header="false" allow-try="true" schema-style="table"></rapi-doc>"#,
                src = escape(&src)
            )
        }
        Ui::SwaggerUi => format!(
            r##"<link rel="stylesheet" href="{SWAGGER_CDN}/swagger-ui.css">
<div id="swagger-ui"></div>
<script src="{SWAGGER_CDN}/swagger-ui-bundle.js"></script>
<script>SwaggerUIBundle({{ url: "{js}", dom_id: "#swagger-ui", deepLinking: true }});</script>"##,
            js = js_string(spec_url)
        ),
        Ui::Scalar => format!(
            r#"<script id="api-reference" data-url="{url}"></script>
<script src="{SCALAR_CDN}"></script>"#
        ),
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>body {{ margin: 0; }}</style>
</head>
<body>
{body}
</body>
</html>
"#
    )
}

pub(crate) fn escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

// inside a <script>: no quote or tag can end it early
fn js_string(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_points_at_the_spec() {
        for ui in [Ui::RapiDoc, Ui::SwaggerUi, Ui::Scalar] {
            let html = page(ui, "A <b>", "/openapi.json", "/docs");
            assert!(html.contains("/openapi.json"), "{ui:?}");
            assert!(html.contains("A &lt;b&gt;"), "{ui:?}");
        }
    }

    #[test]
    fn a_hostile_spec_url_stays_a_string() {
        let html = page(Ui::SwaggerUi, "t", "\"</script><script>alert(1)", "/docs");
        assert!(!html.contains("</script><script>alert"));
    }
}
