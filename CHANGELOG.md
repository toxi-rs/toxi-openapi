# Changelog: `toxi-openapi`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-openapi](https://github.com/toxi-rs/toxi-openapi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Changed

- A request body serializes as `requestBody`, so Swagger UI and client
  generators see it.
- Builds against toxi-core 4.
- New README and crate docs with compiled examples.

## 3.1.1 - 2026-09-28

- **toxi-openapi** (`3.1.1`): docs endpoints serve pre-rendered bytes
  instead of cloning and re-serializing the whole spec per hit.
