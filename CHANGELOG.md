# Changelog: `toxi-openapi`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-openapi](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

An OpenAPI document written from your routes and handler types, with a docs page and no hand-written spec.

### Added

- The document is written from your routes. `router.openapi("/openapi.json")`
  serves it and `.docs_ui("/docs")` adds a docs page. Paths, methods and
  path parameters come from the router; parameter, body and response types
  from the handler's arguments and return type.
- `#[api]` on a handler: the doc comment becomes the summary and
  description, plus tags, operation ids, extra responses, security,
  `public`, `deprecated` and `hidden`. Optional: a route without it is
  still documented with what the router knows.
- Types are described with `schemars` (`#[derive(JsonSchema)]`, re-exported),
  which follows serde's `rename`, `rename_all`, `skip`, `flatten`,
  `default`, `skip_serializing_if` and every enum tagging. Request types
  use deserialize rules, response types serialize rules.
- A type without a schema gives an open body instead of a build error.
  `strict` (feature, or `#[api(strict)]`) makes it an error.
- `OperationInput` and `OperationOutput`, so your own extractors and
  return types can describe themselves.
- `OpenApi`: the same settings without serving, `document(&router)`
  returns the spec. `nest(prefix, &router)` documents another router.
- Security schemes: `bearer_auth()` and `api_key_auth()` match what
  toxi-auth checks. `SecurityScheme` covers the rest.
- The docs page is RapiDoc, served from the binary with the default
  `vendored-ui` feature. `Ui::SwaggerUi` and `Ui::Scalar` load from a CDN.
- `PathItem` has `patch`, `head`, `options` and `trace`. `Operation` has
  `operationId`, `deprecated` and `security`. The document has
  `security`, `tags` and `components.securitySchemes`.
- `Schema::reference`, `Schema::any`, `Schema::of::<T>()`,
  `Schema::from_json` and `Schema::to_json`.

### Fixed

- `Schema` reads back what it wrote. An object or array used to come back
  as a bare type name with its properties or items dropped. Keywords
  without a variant of their own (`format`, `required`, `oneOf`, ...) are
  kept in `Schema::Json`.
- The document comes out in the same order every run: maps are
  `BTreeMap`.

### Changed

- **Breaking:** the maps in the document types (`paths`, `responses`,
  `content`, `properties`, `components.schemas`) are `BTreeMap`, not
  `HashMap`. `Schema::object` takes any iterator of pairs, so a `HashMap`
  still works there.
- **Breaking:** `Schema` has two more variants, `Ref` and `Json`. A
  `match` on it needs arms for them.
- **Breaking:** `ToSchema` is implemented for every `JsonSchema` type.
  Derive `JsonSchema` instead of implementing `ToSchema` by hand.
  `<i32 as ToSchema>::schema()` now carries `"format": "int32"`.

- A request body serializes as `requestBody`, so Swagger UI and client
  generators see it. If you parsed this crate's output by the old
  `request_body` key, read `requestBody`.
- Builds against toxi-core 4. 3.1.1 did not compile against toxi-core 3.2,
  so this is the version to use with a current toxi-core.
- The minimum supported Rust version is now 1.89.
- New README and crate docs with compiled examples.

## 3.1.1 - 2026-09-28

- **toxi-openapi** (`3.1.1`): docs endpoints serve pre-rendered bytes
  instead of cloning and re-serializing the whole spec per hit.
