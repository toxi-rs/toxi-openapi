//! Turning a `Path<T>` or `Query<T>` schema into parameters.

use serde_json::Value;

use super::DescribeCx;
use crate::schema::Schema;
use crate::spec::Parameter;

/// Split a property's description out, OpenAPI puts it on the parameter.
fn take_description(schema: &mut Value) -> Option<String> {
    schema
        .as_object_mut()
        .and_then(|m| m.remove("description"))
        .and_then(|d| d.as_str().map(str::to_string))
}

fn param(mut p: Parameter, mut schema: Value) -> Parameter {
    if let Some(d) = take_description(&mut schema) {
        p.description = Some(d);
    }
    p.schema = Schema::from_json(schema);
    p
}

/// Give the route's path parameters the types `Path<T>` declares.
///
/// A struct matches by field name, a tuple by position, and a single
/// scalar covers every parameter.
pub(crate) fn path(cx: &mut DescribeCx<'_>, schema: Value) {
    let names = cx.path_names.to_vec();
    let props = schema.get("properties").and_then(Value::as_object);
    let items = schema.get("prefixItems").and_then(Value::as_array);
    for (i, name) in names.iter().enumerate() {
        let one = match (props, items) {
            (Some(p), _) => p.get(name).cloned(),
            (_, Some(t)) => t.get(i).cloned(),
            _ => Some(schema.clone()),
        };
        let one = one.unwrap_or_else(|| serde_json::json!({"type": "string"}));
        cx.add_parameter(param(Parameter::path(name, Schema::string()), one));
    }
}

/// One query parameter per field of `Query<T>`.
pub(crate) fn query(cx: &mut DescribeCx<'_>, schema: Value) {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return;
    };
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    for (name, prop) in props {
        let p = Parameter::query(name, Schema::string()).required(required.contains(&name.as_str()));
        cx.add_parameter(param(p, prop.clone()));
    }
}
