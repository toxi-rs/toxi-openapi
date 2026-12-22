# Changelog: `toxi-openapi`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-openapi](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Documentation

- The crate docs opened with "automatic OpenAPI 3.0 schema generation from your route definitions" over a quick start that used a type this crate has never had. They now say what the crate does: nothing is read off the router, there is no derive macro and no attribute on a handler, the document is a value you write, and `AutoDocs` mounts the one you built. The one thing inferred is a `Schema` for a Rust type through `ToSchema`, which covers `String`, `bool`, four integer types, two float types and `Vec<T>` and nothing else.
- Documented what the type model does not reach, so nobody goes looking: `$ref`, `oneOf`, `anyOf`, `enum`, `format`, `nullable`, an object's `required` list, and the `patch`, `head`, `options` and `trace` methods, since `PathItem` holds four. `OpenApiBuilder::new` stamps `3.1.0`.
- Documented the edges a writer hits. `Operation::responses` is always serialized, so an operation with none is written out invalid. `Parameter::path` sets `required: true` and the other three constructors leave it unset. `RequestBody::json` sets `required: true`. `paths` is a `HashMap`, so the key order in the output moves between runs. `components` has no builder method. `to_json` borrows, so it goes before `build`. `Schema` is `untagged`, so it serializes to OpenAPI and does not read back: deserializing an object or an array gives a `Simple` carrying the type name.
- Documented what `with_auto_docs` mounts, `GET /openapi.json` and `GET /api/docs`, that both bodies are rendered once at mount and served as shared bytes, that the paths are fixed, and that `generate_docs_html` embeds the spec inline and pulls `swagger-ui-dist@5` from a CDN, so the page needs the public internet and the spec is in the HTML as well.
- 55 lines of README to 288, and every example in it, and in the crate docs, is compiled and run as a doctest: 24 where there were none.

### Changed

- `src/lib.rs` was 733 lines. It is split into `spec`, `schema`, `builder` and `serve`, all re-exported at the crate root, so no path a caller uses has moved. The largest file is now 477 lines.

### Fixed

- `Operation`'s request body serialized as `request_body`, where OpenAPI spells it `requestBody`. Every reader, Swagger UI included, looks for the camelCase name and finds nothing, so a documented POST appeared in the UI as taking no body at all and generated clients took no argument for it. One serde rename, and the specs this crate writes round-trip through it now.

### Fixed

- 3.1.1 did not compile against toxi-core 3.2.x at all. `json_bytes_response` built a `BoxBody` where `ToxiResponse` wants `Body`, so a project on both crates got `error[E0308]` out of this crate's src/lib.rs:592. It builds with `toxi_core::types::Body`.

### Changed

- Needs toxi-core 4.

## 3.1.1 - 2026-09-28

- **toxi-openapi** (`3.1.1`): docs endpoints serve pre-rendered bytes
  instead of cloning and re-serializing the whole spec per hit.
