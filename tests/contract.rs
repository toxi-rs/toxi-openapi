// One type, read with deserialize rules and written with serialize rules.
use serde::{Deserialize, Serialize};
use toxi_core::{Json, Router};
use toxi_openapi::{api, JsonSchema, OpenApi};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Settings {
    // optional going in, always there coming out
    #[serde(default)]
    theme: String,
}

/// Save settings
#[api]
async fn save(Json(s): Json<Settings>) -> Json<Settings> {
    Json(s)
}

#[test]
fn a_type_that_differs_each_way_gets_two_schemas() {
    let mut router = Router::new();
    router.put("/settings", save);
    let spec = serde_json::to_value(OpenApi::new("S", "1").document(&router)).unwrap();

    let schemas = &spec["components"]["schemas"];
    assert!(schemas["Settings"]["required"].is_null(), "{schemas}");
    assert_eq!(schemas["SettingsOutput"]["required"], serde_json::json!(["theme"]));

    let op = &spec["paths"]["/settings"]["put"];
    assert_eq!(
        op["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Settings"
    );
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/SettingsOutput"
    );
}
