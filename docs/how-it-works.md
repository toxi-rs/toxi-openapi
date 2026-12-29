# How it works

## Two sources

The router and `#[api]` each know part of the story.

**The router.** With the `openapi` feature, `toxi-core` keeps a list of
every route: method, pattern, the handler's type, and the kind of each
argument (a JSON body, a query, a path). It does not know the types inside
`Json<T>` or `Query<T>`. That list is what lets a route without `#[api]`
still show up.

**`#[api]`.** On a handler, the attribute sees the real argument and
return types, written out in the signature. It writes a small function
next to yours that describes them, and registers it under your handler's
type. Your function is not changed: you can still call it directly in a
test.

When the document is written, each route is matched to its `#[api]`
description by the handler's type. A route with no match gets what the
router alone knows.

## Schemas

Types are described by `schemars`. Its derive reads your serde attributes,
so the schema describes the JSON your API actually sends and accepts, and
its output is JSON Schema 2020-12, which is exactly what OpenAPI 3.1 uses.

Inside `#[api]`, each type is tried three ways, best first:

1. The type describes itself (`OperationInput` or `OperationOutput`). For
   `Json<T>` that needs `T: JsonSchema`.
2. Toxi knows the extractor: `Json<T>` is a JSON body, shape unknown.
3. Nothing is known: the argument adds nothing.

This choice is made at compile time, where the types are concrete, so a
type without a schema makes a vaguer document, never a build error. The
`strict` feature, or `#[api(strict)]`, removes the second and third
options.

## Limits

- `#[api]` goes on free functions, not methods or generic functions.
- A handler wrapped in a closure (`|req| show(req)`) is a different type,
  so its `#[api]` is not found and the route gets the router's view.
- A catch-all `*rest` becomes one `{rest}` parameter. OpenAPI has no
  parameter that spans slashes, so docs pages escape a `/` typed into it.
- Routes registered after `openapi(...)` are not in the document.
- `Query<T>` needs a struct to list parameters. A map is skipped.
- Recursive types used in `Path` or `Query` are not inlined.
- Toxi's router has no nesting of its own. To document routes you serve
  under a prefix some other way, use `.nest(prefix, &router)`.

## Cost

With the feature off, nothing here is compiled: no schema code, no route
list, no registry. With it on, the route list costs one small entry per
route at startup, and the document is written once, when `openapi(...)`
finishes. Serving it sends prepared bytes.
