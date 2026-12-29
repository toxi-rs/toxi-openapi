//! [`OpenApiExt`]: serve the generated document and a docs page.

use std::sync::Arc;

use bytes::Bytes;
use toxi_core::Router;

use crate::generate::OpenApi;
use crate::serve::bytes_response;
use crate::spec::{OpenApiSpec, SecurityScheme};
use crate::ui::{self, Ui};

/// Adds [`openapi`](OpenApiExt::openapi) to [`Router`].
pub trait OpenApiExt {
    /// Serve a document of every route registered so far at `path`.
    ///
    /// Returns a [`Docs`] for settings. The routes are added when it is
    /// dropped, at the end of the statement, so register your own routes
    /// first.
    ///
    /// ```rust
    /// use toxi_core::{Json, Router};
    /// use toxi_openapi::OpenApiExt;
    ///
    /// async fn hello() -> Json<String> {
    ///     Json("hi".into())
    /// }
    ///
    /// let mut router = Router::new();
    /// router.get("/hello", hello);
    /// router.openapi("/openapi.json").title("Greeter").docs_ui("/docs");
    /// ```
    fn openapi(&mut self, path: &str) -> Docs<'_>;
}

impl OpenApiExt for Router {
    fn openapi(&mut self, path: &str) -> Docs<'_> {
        Docs {
            router: self,
            api: OpenApi::new("API", "1.0.0"),
            spec_path: path.to_string(),
            ui: None,
        }
    }
}

/// Settings for the served document. See [`OpenApiExt::openapi`].
///
/// Everything [`OpenApi`] has is here too, plus the docs page.
pub struct Docs<'r> {
    router: &'r mut Router,
    api: OpenApi,
    spec_path: String,
    ui: Option<(String, Ui)>,
}

macro_rules! forward {
    ($($(#[$m:meta])* fn $name:ident($($arg:ident: $ty:ty),*);)*) => {$(
        $(#[$m])*
        pub fn $name(mut self, $($arg: $ty),*) -> Self {
            let api = std::mem::replace(&mut self.api, OpenApi::new("", ""));
            self.api = api.$name($($arg),*);
            self
        }
    )*};
}

impl Docs<'_> {
    forward! {
        /// See [`OpenApi::title`].
        fn title(title: impl Into<String>);
        /// See [`OpenApi::version`].
        fn version(version: impl Into<String>);
        /// See [`OpenApi::description`].
        fn description(text: impl Into<String>);
        /// See [`OpenApi::server`].
        fn server(url: impl Into<String>);
        /// See [`OpenApi::tag`].
        fn tag(name: impl Into<String>, description: impl Into<String>);
        /// See [`OpenApi::security_scheme`].
        fn security_scheme(name: impl Into<String>, scheme: SecurityScheme);
        /// See [`OpenApi::bearer_auth`].
        fn bearer_auth();
        /// See [`OpenApi::api_key_auth`].
        fn api_key_auth();
        /// See [`OpenApi::security`].
        fn security(scheme: impl Into<String>);
        /// See [`OpenApi::nest`].
        fn nest(prefix: impl Into<String>, router: &Router);
        /// See [`OpenApi::strict`].
        fn strict(on: bool);
        /// See [`OpenApi::map`].
        fn map(f: impl Fn(&mut OpenApiSpec) + Send + Sync + 'static);
    }

    /// Replace all the settings with a prepared [`OpenApi`].
    pub fn with(mut self, api: OpenApi) -> Self {
        self.api = api;
        self
    }

    /// Serve a docs page at `path`, RapiDoc unless [`Docs::ui`] says
    /// otherwise.
    pub fn docs_ui(mut self, path: &str) -> Self {
        let ui = self.ui.take().map(|(_, ui)| ui).unwrap_or_default();
        self.ui = Some((path.to_string(), ui));
        self
    }

    /// Choose the docs page.
    pub fn ui(mut self, ui: Ui) -> Self {
        let path = self.ui.take().map(|(p, _)| p).unwrap_or_else(|| "/docs".into());
        self.ui = Some((path, ui));
        self
    }

    /// The document as it will be served.
    pub fn spec(&self) -> OpenApiSpec {
        self.api.document(self.router)
    }
}

impl Drop for Docs<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        let spec = self.api.document(self.router);
        let json = Arc::new(Bytes::from(serde_json::to_vec(&spec).unwrap_or_default()));
        self.router.get(&self.spec_path, move || {
            let json = json.clone();
            async move { bytes_response(&json, "application/json", None) }
        });

        let Some((ui_path, ui)) = self.ui.take() else { return };
        let html = Arc::new(Bytes::from(ui::page(ui, &spec.info.title, &self.spec_path, &ui_path)));
        self.router.get(&ui_path, move || {
            let html = html.clone();
            async move { bytes_response(&html, "text/html; charset=utf-8", None) }
        });

        #[cfg(feature = "vendored-ui")]
        if let (Ui::RapiDoc, Some(asset)) = (ui, ui::rapidoc_asset(&ui_path)) {
            let js = Arc::new(Bytes::from_static(ui::RAPIDOC_JS));
            self.router.get(&asset, move || {
                let js = js.clone();
                async move {
                    bytes_response(&js, "text/javascript", Some("public, max-age=86400"))
                }
            });
        }
    }
}
