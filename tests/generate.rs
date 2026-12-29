// The served document: valid OpenAPI 3.1, and the same as the snapshot.
// the shared app has an untyped handler on purpose, which strict refuses
#![cfg(not(feature = "strict"))]
mod common;

use serde_json::{json, Value};
use toxi_openapi::Ui;

fn oas(name: &str) -> Value {
    let path = format!("{}/tests/oas/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Check against the official 3.1 schema, with schema objects checked
/// against the OpenAPI dialect too.
fn validate(doc: &Value) {
    use jsonschema::{Registry, Resource};
    let base = "https://spec.openapis.org/oas/3.1";
    let mut registry = Registry::new();
    for (uri, file) in [
        ("schema/2022-10-07", "schema-2022-10-07.json"),
        ("schema-base/2022-10-07", "schema-base-2022-10-07.json"),
        ("dialect/base", "dialect-base.json"),
        ("meta/base", "meta-base.json"),
    ] {
        registry = registry
            .add(format!("{base}/{uri}"), Resource::from_contents(oas(file)))
            .unwrap();
    }
    let registry = registry.prepare().unwrap();
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$ref": "https://spec.openapis.org/oas/3.1/schema-base/2022-10-07"
        }))
        .expect("the official schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(doc)
        .map(|e| format!("{} at {}", e, e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "not valid OpenAPI 3.1:\n{}", errors.join("\n"));
}

async fn served() -> Value {
    let router = common::app(Ui::RapiDoc);
    let (status, ct, body) = common::get(&router, "/openapi.json").await;
    assert_eq!(status, 200);
    assert_eq!(ct, "application/json");
    serde_json::from_str(&body).unwrap()
}

#[tokio::test]
async fn the_document_is_valid_openapi_3_1() {
    validate(&served().await);
}

#[tokio::test]
async fn the_validator_does_catch_a_broken_document() {
    let mut doc = served().await;
    doc["paths"]["/users"]["get"]["responses"]["200"]
        .as_object_mut()
        .unwrap()
        .remove("description");
    let result = std::panic::catch_unwind(|| validate(&doc));
    assert!(result.is_err(), "a response with no description passed");

    // schema objects are checked against the dialect too
    let mut doc = served().await;
    doc["components"]["schemas"]["User"]["type"] = json!(5);
    assert!(std::panic::catch_unwind(|| validate(&doc)).is_err(), "a bad schema passed");
}

#[tokio::test]
async fn the_document_matches_the_snapshot() {
    let doc = served().await;
    let path = format!("{}/tests/snapshots/users_api.json", env!("CARGO_MANIFEST_DIR"));
    let pretty = serde_json::to_string_pretty(&doc).unwrap() + "\n";
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, &pretty).unwrap();
    }
    let want = std::fs::read_to_string(&path).expect("run with UPDATE_SNAPSHOTS=1 to write it");
    assert_eq!(pretty, want, "the document changed; UPDATE_SNAPSHOTS=1 to accept");
}

#[tokio::test]
async fn types_come_from_the_handlers() {
    let doc = served().await;
    let p = &doc["paths"];

    // path parameter typed by Path<u64>
    let get_user = &p["/users/{id}"]["get"];
    assert_eq!(get_user["parameters"][0]["name"], "id");
    assert_eq!(get_user["parameters"][0]["schema"]["type"], "integer");
    assert_eq!(get_user["operationId"], "getUser");
    assert_eq!(get_user["summary"], "Fetch a user");
    assert_eq!(get_user["security"], json!([{"bearer": []}]));
    assert_eq!(get_user["responses"]["404"]["description"], "no such user");

    // query from a struct, doc comment on the field
    let list = &p["/users"]["get"];
    assert_eq!(list["description"], "A page at a time, newest first.");
    let params = list["parameters"].as_array().unwrap();
    let page = params.iter().find(|q| q["name"] == "page").unwrap();
    assert_eq!(page["in"], "query");
    assert_eq!(page["required"], true);
    assert_eq!(page["description"], "Starts at 1.");
    let per = params.iter().find(|q| q["name"] == "per_page").unwrap();
    assert_eq!(per["required"], false);

    // body by $ref, response under serialize rules
    let create = &p["/users"]["post"];
    assert_eq!(
        create["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/NewUser"
    );
    assert_eq!(create["responses"]["409"]["content"]["application/json"]["schema"]["$ref"], "#/components/schemas/Conflict");
    assert!(create["responses"]["default"].is_object(), "Result adds the error body");

    // tuple path params by position, struct path params by name
    let lookup = &p["/lookup/{name}/{n}"]["get"]["parameters"];
    assert_eq!(lookup[0]["schema"]["type"], "string");
    assert_eq!(lookup[1]["schema"]["type"], "integer");
    let comment = &p["/posts/{post_id}/comments/{id}"]["patch"];
    assert_eq!(comment["parameters"][1]["name"], "id");
    assert_eq!(comment["deprecated"], true);

    // form, bytes, text
    assert!(p["/signup"]["post"]["requestBody"]["content"]["application/x-www-form-urlencoded"].is_object());
    assert_eq!(p["/signup"]["post"]["security"], json!([]));
    assert!(p["/users/{id}/avatar"]["put"]["requestBody"]["content"]["application/octet-stream"].is_object());

    // nested router, custom extractor adds its security
    let keys = &p["/admin/keys"]["post"];
    assert_eq!(keys["security"], json!([{"api_key": []}]));
    assert_eq!(keys["requestBody"]["content"]["text/plain"]["schema"]["type"], "string");

    // hidden is gone, the docs routes are not documented
    assert!(p.get("/secret").is_none());
    assert!(p.get("/openapi.json").is_none());
}

#[tokio::test]
async fn serde_attributes_are_respected() {
    let doc = served().await;
    let s = &doc["components"]["schemas"];

    let user = &s["User"];
    let props = user["properties"].as_object().unwrap();
    assert!(props.contains_key("displayName"), "rename_all");
    assert!(!props.contains_key("password_hash"), "skip");
    assert!(props.contains_key("created_at"), "flatten");
    assert_eq!(props["displayName"]["description"], "Shown to other users.");
    let required = user["required"].as_array().unwrap();
    assert!(!required.contains(&json!("email")), "skip_serializing_if makes it optional");

    assert!(s["NewUser"]["properties"].get("name").is_some(), "rename");
    assert_eq!(s["Role"]["enum"], json!(["admin", "read_only"]));

    // internally tagged
    let shape = serde_json::to_string(&s["Shape"]).unwrap();
    assert!(shape.contains("\"const\":\"circle\""), "{shape}");
    // adjacently tagged
    let event = serde_json::to_string(&s["Event"]).unwrap();
    assert!(event.contains("\"kind\"") && event.contains("\"data\""), "{event}");
    // untagged
    assert!(s["IdOrName"]["anyOf"].is_array());
}

#[tokio::test]
async fn untyped_handlers_still_appear() {
    let doc = served().await;
    let p = &doc["paths"];

    // #[api] with a type that has no schema: an open JSON body
    let opaque = &p["/opaque"]["post"];
    assert_eq!(opaque["requestBody"]["content"]["application/json"]["schema"], json!({}));
    assert_eq!(opaque["responses"]["200"]["content"]["application/json"]["schema"], json!({}));
    assert!(opaque["responses"]["default"].is_object());

    // no #[api]: what the router knows, and an id from the function name
    let logout = &p["/session"]["delete"];
    assert_eq!(logout["operationId"], "logout");
    assert_eq!(logout["requestBody"]["content"]["application/json"]["schema"], json!({}));
    assert_eq!(p["/health"]["get"]["responses"]["200"]["content"]["application/json"]["schema"], json!({}));
    assert_eq!(p["/files/{rest}"]["get"]["parameters"][0]["in"], "path");
}

#[tokio::test]
async fn ids_are_unique_and_the_document_is_stable() {
    let a = served().await;
    let b = served().await;
    assert_eq!(a, b);
    let mut ids = Vec::new();
    for item in a["paths"].as_object().unwrap().values() {
        for op in item.as_object().unwrap().values() {
            ids.push(op["operationId"].as_str().unwrap().to_string());
        }
    }
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n);
}
