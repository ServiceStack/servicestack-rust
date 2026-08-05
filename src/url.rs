//! URL and QueryString helpers shared by the async and blocking clients.

use crate::error::Result;
use serde::Serialize;
use serde_json::Value;

/// Whether the HTTP Method sends the Request DTO in the Request Body,
/// otherwise it's sent in the QueryString.
pub fn has_request_body(method: &str) -> bool {
    !matches!(
        method.to_ascii_uppercase().as_str(),
        "GET" | "DELETE" | "HEAD" | "OPTIONS"
    )
}

/// Joins URL path segments with a single "/" separator.
pub fn combine_with(base_path: &str, path: &str) -> String {
    let base = base_path.trim_end_matches('/');
    let path = path.trim_matches('/');
    if path.is_empty() {
        base.to_string()
    } else if base.is_empty() {
        path.to_string()
    } else {
        format!("{base}/{path}")
    }
}

/// Converts a relative path into an absolute URL of `base_url`.
pub fn to_absolute_url(base_url: &str, path_or_url: &str) -> String {
    if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") {
        path_or_url.to_string()
    } else {
        combine_with(base_url, path_or_url)
    }
}

/// Appends the populated properties of a Request DTO to the URL's QueryString.
pub fn append_dto_query_string<T: Serialize>(url: &str, dto: &T) -> Result<String> {
    let value = serde_json::to_value(dto)?;
    let mut args: Vec<(String, String)> = Vec::new();
    if let Value::Object(map) = value {
        for (key, val) in map {
            if val.is_null() {
                continue;
            }
            args.push((key, qs_value(&val)));
        }
    }
    Ok(append_query_string(url, &args))
}

/// Appends `args` to the URL's QueryString.
pub fn append_query_string<K: AsRef<str>, V: AsRef<str>>(url: &str, args: &[(K, V)]) -> String {
    if args.is_empty() {
        return url.to_string();
    }
    let mut to = String::from(url);
    let mut sep = if url.contains('?') { '&' } else { '?' };
    for (key, val) in args {
        to.push(sep);
        sep = '&';
        to.push_str(&encode_uri_component(key.as_ref()));
        to.push('=');
        to.push_str(&encode_uri_component(val.as_ref()));
    }
    to
}

/// Converts a JSON value into its ServiceStack QueryString representation.
pub fn qs_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(items) => {
            let vals: Vec<String> = items.iter().map(qs_value).collect();
            format!("[{}]", vals.join(","))
        }
        Value::Object(map) => {
            let vals: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}:{}", k, qs_value(v)))
                .collect();
            format!("{{{}}}", vals.join(","))
        }
    }
}

/// Percent-encodes a QueryString name or value.
pub fn encode_uri_component(value: &str) -> String {
    let mut to = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                to.push(*byte as char)
            }
            b' ' => to.push('+'),
            _ => to.push_str(&format!("%{byte:02X}")),
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn combines_url_paths() {
        assert_eq!(combine_with("https://x.org", "api"), "https://x.org/api");
        assert_eq!(combine_with("https://x.org/", "/api/"), "https://x.org/api");
        assert_eq!(combine_with("https://x.org", ""), "https://x.org");
    }

    #[test]
    fn resolves_absolute_urls() {
        assert_eq!(
            to_absolute_url("https://x.org", "/api/Hello"),
            "https://x.org/api/Hello"
        );
        assert_eq!(
            to_absolute_url("https://x.org", "https://y.org/api"),
            "https://y.org/api"
        );
    }

    #[test]
    fn appends_query_string() {
        assert_eq!(
            append_query_string("/api/Hello", &[("name", "World")]),
            "/api/Hello?name=World"
        );
        assert_eq!(
            append_query_string("/api/Hello?a=1", &[("name", "A B&C")]),
            "/api/Hello?a=1&name=A+B%26C"
        );
        assert_eq!(
            append_query_string::<&str, &str>("/api/Hello", &[]),
            "/api/Hello"
        );
    }

    #[test]
    fn formats_query_string_values() {
        assert_eq!(qs_value(&json!("World")), "World");
        assert_eq!(qs_value(&json!(true)), "true");
        assert_eq!(qs_value(&json!(10)), "10");
        assert_eq!(qs_value(&json!([1, 2, 3])), "[1,2,3]");
        assert_eq!(qs_value(&json!({"a":1,"b":2})), "{a:1,b:2}");
        assert_eq!(qs_value(&Value::Null), "");
    }

    #[test]
    fn encodes_utf8_components() {
        assert_eq!(encode_uri_component("a b"), "a+b");
        assert_eq!(encode_uri_component("ü"), "%C3%BC");
    }

    #[test]
    fn methods_with_request_bodies() {
        assert!(has_request_body("POST"));
        assert!(has_request_body("put"));
        assert!(!has_request_body("GET"));
        assert!(!has_request_body("delete"));
    }
}
