# Changelog: `toxi-openapi`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-openapi](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Fixed

- `Operation`'s request body serialized as `request_body`, where OpenAPI spells it `requestBody`. Every reader, Swagger UI included, looks for the camelCase name and finds nothing, so a documented POST appeared in the UI as taking no body at all and generated clients took no argument for it. One serde rename, and the specs this crate writes round-trip through it now.

### Fixed

- 3.1.1 did not compile against toxi-core 3.2.x at all. `json_bytes_response` built a `BoxBody` where `ToxiResponse` wants `Body`, so a project on both crates got `error[E0308]` out of this crate's src/lib.rs:592. It builds with `toxi_core::types::Body`.

### Changed

- Needs toxi-core 4.

## 3.1.1 - 2026-09-28

- **toxi-openapi** (`3.1.1`): docs endpoints serve pre-rendered bytes
  instead of cloning and re-serializing the whole spec per hit.
