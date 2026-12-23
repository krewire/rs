//! Cross-language Krewire polyglot bridge contract for Rust services.

use std::collections::HashMap;

/// Runtime context resolved from `KRW_*` environment variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeContext {
    pub env: String,
    pub debug: bool,
    pub auth_url: String,
    pub request_id: String,
}

/// Resolves Krewire runtime context from an environment map.
pub fn read_bridge_context(env_map: &HashMap<String, String>, request_id: &str) -> BridgeContext {
    let raw_env = env_map.get("KRW_ENV").map(|s| s.trim()).unwrap_or("");
    let raw_debug = env_map
        .get("KRW_DEBUG")
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let auth_url = env_map
        .get("KRW_AUTH_URL")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let req_id = if !request_id.is_empty() {
        request_id.to_string()
    } else {
        env_map
            .get("KRW_REQUEST_ID")
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };

    BridgeContext {
        env: if raw_env.is_empty() {
            "local".to_string()
        } else {
            raw_env.to_string()
        },
        debug: matches!(raw_debug.as_str(), "1" | "true" | "yes"),
        auth_url,
        request_id: req_id,
    }
}

/// Extracts a Bearer token from an HTTP Authorization header.
pub fn extract_bearer_token(authorization_header: Option<&str>) -> String {
    let Some(raw) = authorization_header else {
        return String::new();
    };
    let trimmed = raw.trim();
    if trimmed.len() < 7 {
        return String::new();
    }
    if !trimmed[..7].eq_ignore_ascii_case("bearer ") {
        return String::new();
    }
    trimmed[7..].trim().to_string()
}

/// Builds a canonical Krewire cross-service JSON error envelope.
pub fn error_envelope_json(code: &str, message: &str, request_id: &str) -> String {
    fn esc(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"")
    }
    if request_id.is_empty() {
        format!(
            r#"{{"error":{{"code":"{}","message":"{}"}}}}"#,
            esc(code),
            esc(message)
        )
    } else {
        format!(
            r#"{{"error":{{"code":"{}","message":"{}","request_id":"{}"}}}}"#,
            esc(code),
            esc(message),
            esc(request_id)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_bridge_context() {
        let mut env = HashMap::new();
        env.insert("KRW_ENV".into(), "production".into());
        env.insert("KRW_DEBUG".into(), "1".into());
        env.insert("KRW_AUTH_URL".into(), "https://auth.krewire.com".into());

        let ctx = read_bridge_context(&env, "req-rs-1");
        assert_eq!(ctx.env, "production");
        assert!(ctx.debug);
        assert_eq!(ctx.auth_url, "https://auth.krewire.com");
        assert_eq!(ctx.request_id, "req-rs-1");
    }

    #[test]
    fn test_extract_bearer_token() {
        assert_eq!(extract_bearer_token(Some("Bearer tok_rs")), "tok_rs");
        assert_eq!(extract_bearer_token(Some("bearer  tok_2 ")), "tok_2");
        assert_eq!(extract_bearer_token(Some("Basic xyz")), "");
        assert_eq!(extract_bearer_token(None), "");
    }

    #[test]
    fn test_error_envelope_json() {
        assert_eq!(
            error_envelope_json("UNAUTHORIZED", "missing token", "req-rs-1"),
            r#"{"error":{"code":"UNAUTHORIZED","message":"missing token","request_id":"req-rs-1"}}"#
        );
    }
}
