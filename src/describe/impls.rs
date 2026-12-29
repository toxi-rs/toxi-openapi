//! [`OperationInput`] and [`OperationOutput`] for Toxi's own types.

use schemars::JsonSchema;
use toxi_core::{Cookies, Form, Json, Path, Query, RawBody, State, Trace, WebSocketUpgrade};
use toxi_core::{ToxiRequest, ToxiResponse};

use super::{ok_json, params, DescribeCx, OperationInput, OperationOutput};
use crate::schema::Schema;
use crate::spec::{RequestBody, Response};

impl<T: JsonSchema> OperationInput for Path<T> {
    fn describe(cx: &mut DescribeCx<'_>) {
        let schema = cx.schemas.inline::<T>();
        params::path(cx, schema);
    }
}

impl<T: JsonSchema> OperationInput for Query<T> {
    fn describe(cx: &mut DescribeCx<'_>) {
        let schema = cx.schemas.inline::<T>();
        params::query(cx, schema);
    }
}

impl<T: JsonSchema> OperationInput for Json<T> {
    fn describe(cx: &mut DescribeCx<'_>) {
        let schema = cx.input_schema::<T>();
        cx.set_request_body(RequestBody::json(schema));
    }
}

impl<T: JsonSchema> OperationInput for Form<T> {
    fn describe(cx: &mut DescribeCx<'_>) {
        let schema = cx.input_schema::<T>();
        cx.set_request_body(RequestBody::new("application/x-www-form-urlencoded", schema));
    }
}

impl OperationInput for RawBody<String> {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.set_request_body(RequestBody::new("text/plain", Schema::string()));
    }
}

impl OperationInput for RawBody<bytes::Bytes> {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.set_request_body(binary_body());
    }
}

impl OperationInput for RawBody<Vec<u8>> {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.set_request_body(binary_body());
    }
}

pub(crate) fn binary_body() -> RequestBody {
    let schema = Schema::from_json(serde_json::json!({"type": "string", "format": "binary"}));
    RequestBody::new("application/octet-stream", schema)
}

pub(crate) fn multipart_body() -> RequestBody {
    RequestBody::new("multipart/form-data", Schema::from_json(serde_json::json!({"type": "object"})))
}

#[cfg(feature = "multipart")]
impl OperationInput for toxi_core::multipart::Multipart {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.set_request_body(multipart_body());
    }
}

impl OperationInput for WebSocketUpgrade {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.add_response("101", Response::new("Switching to WebSocket"));
    }
}

// nothing a client sends on purpose
impl<T> OperationInput for State<T> {
    fn describe(_: &mut DescribeCx<'_>) {}
}

impl OperationInput for Cookies {
    fn describe(_: &mut DescribeCx<'_>) {}
}

impl OperationInput for Trace {
    fn describe(_: &mut DescribeCx<'_>) {}
}

impl OperationInput for ToxiRequest {
    fn describe(_: &mut DescribeCx<'_>) {}
}

impl<T: JsonSchema> OperationOutput for Json<T> {
    fn describe(cx: &mut DescribeCx<'_>) {
        let schema = cx.output_schema::<T>();
        cx.add_response("200", ok_json(schema));
    }
}

impl OperationOutput for ToxiResponse {
    fn describe(cx: &mut DescribeCx<'_>) {
        cx.add_response("200", Response::new("OK"));
    }
}

impl<T: OperationOutput, E> OperationOutput for Result<T, E> {
    fn describe(cx: &mut DescribeCx<'_>) {
        T::describe(cx);
        error_response(cx);
    }
}

/// The body Toxi sends for an error, `{"error": "..."}`.
pub(crate) fn error_response(cx: &mut DescribeCx<'_>) {
    if cx.op.responses.contains_key("default") {
        return;
    }
    let schema = Schema::from_json(serde_json::json!({
        "type": "object",
        "properties": { "error": { "type": "string" } },
        "required": ["error"]
    }));
    cx.add_response("default", Response::json("Error", schema));
}
