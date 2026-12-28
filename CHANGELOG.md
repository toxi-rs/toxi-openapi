# Changelog: `toxi-openapi`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-openapi](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Changed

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
