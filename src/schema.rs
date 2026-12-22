//! [`Schema`] and [`ToSchema`].

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The slice of JSON Schema this crate models.
///
/// Five scalars plus `object` and `array`. No `$ref`, no `oneOf`, no
/// `enum`, no `format`, no `nullable`, and no `required` list on an
/// object.
///
/// ```rust
/// use std::collections::HashMap;
/// use toxi_openapi::Schema;
///
/// let user = Schema::object(HashMap::from([
///     ("id".to_string(), Schema::integer()),
///     ("tags".to_string(), Schema::array(Schema::string())),
/// ]));
///
/// let json = serde_json::to_value(&user).unwrap();
/// assert_eq!(json["type"], "object");
/// assert_eq!(json["properties"]["tags"]["items"]["type"], "string");
/// ```
///
/// This serializes to OpenAPI and does not read back: the enum is
/// `untagged` and [`Schema::Simple`] matches first, so deserializing an
/// object or an array gives a `Simple` carrying its type name and nothing
/// else. Build documents with these types; read documents with
/// `serde_json::Value`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Schema {
    /// A simple scalar type.
    Simple {
        /// Schema type name (e.g. `string`, `integer`).
        #[serde(rename = "type")]
        type_name: String,
    },
    /// An object type with named properties.
    Object {
        /// Always `object`.
        #[serde(rename = "type")]
        type_name: String,
        /// Map of property names to their schemas.
        properties: HashMap<String, Box<Schema>>,
    },
    /// An array type with a single item schema.
    Array {
        /// Always `array`.
        #[serde(rename = "type")]
        type_name: String,
        /// Schema for array items.
        items: Box<Schema>,
    },
}

impl Schema {
    /// Create a string schema.
    pub fn string() -> Self {
        Self::Simple {
            type_name: "string".to_string(),
        }
    }

    /// Create an integer schema.
    pub fn integer() -> Self {
        Self::Simple {
            type_name: "integer".to_string(),
        }
    }

    /// Create a number schema.
    pub fn number() -> Self {
        Self::Simple {
            type_name: "number".to_string(),
        }
    }

    /// Create a boolean schema.
    pub fn boolean() -> Self {
        Self::Simple {
            type_name: "boolean".to_string(),
        }
    }

    /// Create an object schema with the given properties.
    pub fn object(properties: HashMap<String, Schema>) -> Self {
        Self::Object {
            type_name: "object".to_string(),
            properties: properties
                .into_iter()
                .map(|(k, v)| (k, Box::new(v)))
                .collect(),
        }
    }

    /// Create an array schema with the given item type.
    pub fn array(items: Schema) -> Self {
        Self::Array {
            type_name: "array".to_string(),
            items: Box::new(items),
        }
    }
}

/// A [`Schema`] for a Rust type.
///
/// Implemented for `String`, `bool`, `i32`, `i64`, `u32`, `u64`, `f32`,
/// `f64` and `Vec<T> where T: ToSchema`. There is no derive macro and
/// nothing else is covered, `&str`, `u8`, `usize`, `Option<T>`, maps and
/// your own structs included. Implement it where you want it.
///
/// ```rust
/// use toxi_openapi::{Schema, ToSchema};
///
/// struct UserId(u64);
///
/// impl ToSchema for UserId {
///     fn schema() -> Schema {
///         Schema::integer()
///     }
/// }
///
/// assert!(matches!(<Vec<UserId> as ToSchema>::schema(), Schema::Array { .. }));
/// ```
pub trait ToSchema {
    /// Resolve the schema representation for this type.
    fn schema() -> Schema;
}

impl ToSchema for String {
    fn schema() -> Schema {
        Schema::string()
    }
}
impl ToSchema for bool {
    fn schema() -> Schema {
        Schema::boolean()
    }
}
impl ToSchema for i32 {
    fn schema() -> Schema {
        Schema::integer()
    }
}
impl ToSchema for i64 {
    fn schema() -> Schema {
        Schema::integer()
    }
}
impl ToSchema for u32 {
    fn schema() -> Schema {
        Schema::integer()
    }
}
impl ToSchema for u64 {
    fn schema() -> Schema {
        Schema::integer()
    }
}
impl ToSchema for f32 {
    fn schema() -> Schema {
        Schema::number()
    }
}
impl ToSchema for f64 {
    fn schema() -> Schema {
        Schema::number()
    }
}
impl<T: ToSchema> ToSchema for Vec<T> {
    fn schema() -> Schema {
        Schema::array(T::schema())
    }
}
