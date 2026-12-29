//! The schema generators behind one document.
//!
//! Two of them: what a client sends is read with serde's deserialize rules
//! and what the server sends with its serialize rules, so a field with
//! `default` is optional in a request and one with `skip_serializing_if`
//! is optional in a response. When one type comes out differently each
//! way, the response copy is renamed `{Name}Output`.

use schemars::generate::{SchemaGenerator, SchemaSettings};
use schemars::JsonSchema;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

use crate::schema::Schema;
use crate::spec::OpenApiSpec;

const PREFIX: &str = "#/components/schemas/";

pub(crate) struct Schemas {
    input: SchemaGenerator,
    output: SchemaGenerator,
    inline: SchemaGenerator,
}

fn settings() -> SchemaSettings {
    SchemaSettings::draft2020_12().with(|s| {
        s.definitions_path = "/components/schemas".into();
        s.meta_schema = None;
    })
}

impl Schemas {
    pub(crate) fn new() -> Self {
        Self {
            input: settings().for_deserialize().into_generator(),
            output: settings().for_serialize().into_generator(),
            inline: SchemaSettings::draft2020_12()
                .with(|s| {
                    s.inline_subschemas = true;
                    s.meta_schema = None;
                })
                .into_generator(),
        }
    }

    pub(crate) fn input<T: JsonSchema + ?Sized>(&mut self) -> Schema {
        Schema::from_json(self.input.subschema_for::<T>().to_value())
    }

    pub(crate) fn output<T: JsonSchema + ?Sized>(&mut self) -> Schema {
        Schema::from_json(self.output.subschema_for::<T>().to_value())
    }

    /// Everything inline, for splitting into parameters.
    pub(crate) fn inline<T: JsonSchema + ?Sized>(&mut self) -> Value {
        let mut v = self.inline.root_schema_for::<T>().to_value();
        if let Some(m) = v.as_object_mut() {
            m.remove("title");
            m.remove("$schema");
        }
        v
    }

    /// Move the collected definitions into `components.schemas`.
    pub(crate) fn finish(mut self, spec: &mut OpenApiSpec) {
        let input = self.input.take_definitions(true);
        let mut output = self.output.take_definitions(true);

        let mut renames = BTreeMap::new();
        for (name, schema) in &output {
            if input.get(name).is_some_and(|s| s != schema) {
                let mut new = format!("{name}Output");
                while input.contains_key(&new) || output.contains_key(&new) {
                    new.push('_');
                }
                renames.insert(format!("{PREFIX}{name}"), format!("{PREFIX}{new}"));
            }
        }
        if !renames.is_empty() {
            output = output
                .into_iter()
                .map(|(name, mut schema)| {
                    rewrite(&mut schema, &renames);
                    let key = format!("{PREFIX}{name}");
                    let name = renames
                        .get(&key)
                        .map(|n| n[PREFIX.len()..].to_string())
                        .unwrap_or(name);
                    (name, schema)
                })
                .collect::<Map<_, _>>();
            for item in spec.paths.values_mut() {
                for op in item.operations_mut() {
                    for resp in op.responses.values_mut() {
                        for media in resp.content.iter_mut().flat_map(|c| c.values_mut()) {
                            let mut v = media.schema.to_json();
                            rewrite(&mut v, &renames);
                            media.schema = Schema::from_json(v);
                        }
                    }
                }
            }
        }

        let mut all: BTreeMap<String, Schema> = BTreeMap::new();
        for (name, schema) in input.into_iter().chain(output) {
            all.entry(name).or_insert_with(|| Schema::from_json(schema));
        }
        if !all.is_empty() {
            let components = spec.components.get_or_insert_with(Default::default);
            let schemas = components.schemas.get_or_insert_with(Default::default);
            for (name, schema) in all {
                schemas.entry(name).or_insert(schema);
            }
        }
    }
}

fn rewrite(v: &mut Value, renames: &BTreeMap<String, String>) {
    match v {
        Value::Object(m) => {
            for (k, child) in m.iter_mut() {
                match child {
                    Value::String(s) if k == "$ref" => {
                        if let Some(new) = renames.get(s.as_str()) {
                            *s = new.clone();
                        }
                    }
                    _ => rewrite(child, renames),
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|c| rewrite(c, renames)),
        _ => {}
    }
}
