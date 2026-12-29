//! [`Schema`] and [`ToSchema`].

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A JSON Schema, as it sits in an OpenAPI 3.1 document.
///
/// The first four variants are the shapes the constructors build. Anything
/// else, a schema generated from one of your types included, is kept as
/// JSON in [`Schema::Json`]. Reading a document back gives the same value
/// you wrote: a variant only matches when it accounts for every key.
///
/// ```rust
/// use toxi_openapi::Schema;
///
/// let user = Schema::object([
///     ("id", Schema::integer()),
///     ("tags", Schema::array(Schema::string())),
/// ]);
///
/// let json = serde_json::to_value(&user).unwrap();
/// assert_eq!(json["type"], "object");
/// assert_eq!(json["properties"]["tags"]["items"]["type"], "string");
///
/// // and it reads back as it was
/// let back: Schema = serde_json::from_value(json).unwrap();
/// assert_eq!(back, user);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Schema {
    /// `{"type": "string"}` and the other scalars.
    Simple {
        /// The type name, `string`, `integer` and so on.
        #[serde(rename = "type")]
        type_name: String,
    },
    /// An object with named properties.
    Object {
        /// Always `object`.
        #[serde(rename = "type")]
        type_name: String,
        /// Property names to their schemas.
        properties: BTreeMap<String, Box<Schema>>,
    },
    /// An array of one item schema.
    Array {
        /// Always `array`.
        #[serde(rename = "type")]
        type_name: String,
        /// The item schema.
        items: Box<Schema>,
    },
    /// `{"$ref": "#/components/schemas/User"}`.
    Ref {
        /// The reference.
        #[serde(rename = "$ref")]
        reference: String,
    },
    /// Any other schema, as JSON.
    Json(serde_json::Value),
}

impl Schema {
    fn simple(name: &str) -> Self {
        Self::Simple {
            type_name: name.to_string(),
        }
    }

    /// `{"type": "string"}`.
    pub fn string() -> Self {
        Self::simple("string")
    }

    /// `{"type": "integer"}`.
    pub fn integer() -> Self {
        Self::simple("integer")
    }

    /// `{"type": "number"}`.
    pub fn number() -> Self {
        Self::simple("number")
    }

    /// `{"type": "boolean"}`.
    pub fn boolean() -> Self {
        Self::simple("boolean")
    }

    /// An object with these properties. A `HashMap`, a `BTreeMap` or an
    /// array of pairs all work.
    pub fn object<K: Into<String>>(properties: impl IntoIterator<Item = (K, Schema)>) -> Self {
        Self::Object {
            type_name: "object".to_string(),
            properties: properties
                .into_iter()
                .map(|(k, v)| (k.into(), Box::new(v)))
                .collect(),
        }
    }

    /// An array of `items`.
    pub fn array(items: Schema) -> Self {
        Self::Array {
            type_name: "array".to_string(),
            items: Box::new(items),
        }
    }

    /// A reference to `#/components/schemas/{name}`.
    pub fn reference(name: &str) -> Self {
        Self::Ref {
            reference: format!("#/components/schemas/{name}"),
        }
    }

    /// The empty schema, `{}`: any value.
    pub fn any() -> Self {
        Self::Json(serde_json::Value::Object(Default::default()))
    }

    /// Wrap a schema written as JSON, picking the variant that fits.
    ///
    /// ```rust
    /// use toxi_openapi::Schema;
    ///
    /// let s = Schema::from_json(serde_json::json!({"type": "string"}));
    /// assert_eq!(s, Schema::string());
    /// ```
    pub fn from_json(value: serde_json::Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or(Self::Json(value))
    }

    /// The schema as JSON.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_default()
    }

    /// The schema of a type that derives `JsonSchema`, with everything it
    /// refers to written inline.
    ///
    /// ```rust
    /// use toxi_openapi::Schema;
    ///
    /// assert_eq!(Schema::of::<String>(), Schema::string());
    /// ```
    pub fn of<T: schemars::JsonSchema + ?Sized>() -> Self {
        let mut value = schemars::generate::SchemaSettings::draft2020_12()
            .with(|s| {
                s.inline_subschemas = true;
                s.meta_schema = None;
            })
            .into_generator()
            .into_root_schema_for::<T>()
            .to_value();
        if let Some(map) = value.as_object_mut() {
            map.remove("title");
        }
        Self::from_json(value)
    }
}

/// The [`Schema`] of a Rust type.
///
/// Implemented for every type that implements `schemars::JsonSchema`, which
/// is what `#[derive(JsonSchema)]` gives you, and the standard library types
/// already. See [`Schema::of`].
///
/// ```rust
/// use toxi_openapi::{Schema, ToSchema};
///
/// assert_eq!(<String as ToSchema>::schema(), Schema::string());
/// assert!(matches!(<Vec<String> as ToSchema>::schema(), Schema::Array { .. }));
/// ```
pub trait ToSchema {
    /// The schema.
    fn schema() -> Schema;
}

impl<T: schemars::JsonSchema + ?Sized> ToSchema for T {
    fn schema() -> Schema {
        Schema::of::<T>()
    }
}
