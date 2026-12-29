//! Route patterns to OpenAPI path templates, and default operation ids.

use toxi_core::router::describe::RouteInfo;

/// `/users/:id` to `/users/{id}`, with the parameter names.
///
/// A catch-all `*rest` becomes `{rest}`, and a bare `*` becomes `{path}`.
/// OpenAPI has no multi-segment parameter, so docs pages will escape a
/// slash typed into it.
pub(crate) fn template(prefix: &str, pattern: &str) -> (String, Vec<String>) {
    let joined = format!("{}/{}", prefix.trim_end_matches('/'), pattern.trim_start_matches('/'));
    let mut names = Vec::new();
    let mut out = String::new();
    for seg in joined.split('/').filter(|s| !s.is_empty()) {
        out.push('/');
        let name = seg
            .strip_prefix(':')
            .or_else(|| seg.strip_prefix('*').map(|n| if n.is_empty() { "path" } else { n }));
        match name {
            Some(n) => {
                out.push_str(&format!("{{{n}}}"));
                names.push(n.to_string());
            }
            None => out.push_str(seg),
        }
    }
    if out.is_empty() {
        out.push('/');
    }
    (out, names)
}

/// The handler's function name, or method and path for a closure.
pub(crate) fn operation_id(info: &RouteInfo) -> String {
    let last = info.handler_name.rsplit("::").next().unwrap_or("");
    let plain = !last.is_empty() && last.chars().all(|c| c.is_alphanumeric() || c == '_');
    if plain {
        return last.to_string();
    }
    let mut id = info.method.as_str().to_lowercase();
    for part in info.path.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()) {
        id.push('_');
        id.push_str(part);
    }
    id
}

#[cfg(test)]
mod tests {
    use super::template;

    #[test]
    fn patterns_become_templates() {
        assert_eq!(template("", "/users/:id").0, "/users/{id}");
        assert_eq!(template("/v1", "/files/*rest").0, "/v1/files/{rest}");
        assert_eq!(template("/v1/", "/").0, "/v1");
        assert_eq!(template("", "/").0, "/");
        assert_eq!(template("", "/a/*").1, ["path"]);
    }
}
