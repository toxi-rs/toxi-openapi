// Schema and the document types read back what they wrote.
// the shared app has an untyped handler on purpose, which strict refuses
#![cfg(not(feature = "strict"))]
mod common;

use serde_json::json;
use toxi_openapi::{OpenApiSpec, Schema, Ui};

fn back(schema: &Schema) -> Schema {
    serde_json::from_str(&serde_json::to_string(schema).unwrap()).unwrap()
}

#[test]
fn every_constructor_round_trips() {
    let cases = [
        Schema::string(),
        Schema::integer(),
        Schema::number(),
        Schema::boolean(),
        Schema::any(),
        Schema::reference("User"),
        Schema::array(Schema::array(Schema::string())),
        Schema::object([
            ("id", Schema::integer()),
            ("tags", Schema::array(Schema::string())),
            ("owner", Schema::reference("User")),
        ]),
    ];
    for s in cases {
        assert_eq!(back(&s), s);
    }
}

// the old untagged enum matched Simple first and dropped these
#[test]
fn an_object_keeps_its_properties() {
    let s = Schema::object([("name", Schema::string())]);
    match back(&s) {
        Schema::Object { properties, .. } => assert!(properties.contains_key("name")),
        other => panic!("came back as {other:?}"),
    }
}

#[test]
fn an_array_keeps_its_items() {
    assert!(matches!(back(&Schema::array(Schema::integer())), Schema::Array { .. }));
}

#[test]
fn keywords_the_variants_do_not_model_survive() {
    let raw = json!({
        "type": "object",
        "properties": { "email": { "type": "string", "format": "email" } },
        "required": ["email"],
        "additionalProperties": false
    });
    let s = Schema::from_json(raw.clone());
    assert!(matches!(s, Schema::Json(_)));
    assert_eq!(s.to_json(), raw);
    assert_eq!(back(&s).to_json(), raw);

    for raw in [
        json!({"type": "string", "format": "uuid"}),
        json!({"type": ["string", "null"]}),
        json!({"oneOf": [{"type": "integer"}, {"type": "string"}]}),
        json!({"$ref": "#/components/schemas/X", "description": "with a sibling"}),
        json!(true),
    ] {
        assert_eq!(back(&Schema::from_json(raw.clone())).to_json(), raw);
    }
}

#[tokio::test]
async fn a_generated_document_round_trips_through_the_types() {
    let router = common::app(Ui::RapiDoc);
    let (_, _, body) = common::get(&router, "/openapi.json").await;
    let raw: serde_json::Value = serde_json::from_str(&body).unwrap();
    let typed: OpenApiSpec = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(serde_json::to_value(&typed).unwrap(), raw);
}
