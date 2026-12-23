//! Framework-agnostic HTTP adapter for Axum, Actix, or Tower services.

use std::collections::HashMap;

use krewire_bridge::{error_envelope_json, extract_bearer_token, read_bridge_context, BridgeContext};

/// Extracted Krewire runtime context and Bearer token for a single HTTP request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestAdapterResult {
    pub context: BridgeContext,
    pub token: String,
}

/// Adapts HTTP headers and environment variables into a Krewire RequestAdapterResult.
pub fn adapt_headers(
    headers: &HashMap<String, String>,
    env_map: &HashMap<String, String>,
) -> RequestAdapterResult {
    let req_id = headers
        .get("x-request-id")
        .or_else(|| headers.get("X-Request-Id"))
        .map(|s| s.as_str())
        .unwrap_or("");
    let auth = headers
        .get("authorization")
        .or_else(|| headers.get("Authorization"))
        .map(|s| s.as_str());

    RequestAdapterResult {
        context: read_bridge_context(env_map, req_id),
        token: extract_bearer_token(auth),
    }
}

/// Returns a canonical 401 Unauthorized JSON payload.
pub fn unauthorized_json(message: &str, request_id: &str) -> String {
    error_envelope_json("UNAUTHORIZED", message, request_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adapt_headers() {
        let mut headers = HashMap::new();
        headers.insert("Authorization".into(), "Bearer tok_axum".into());
        headers.insert("X-Request-Id".into(), "req-rs-web-1".into());

        let mut env = HashMap::new();
        env.insert("KRW_ENV".into(), "production".into());
        env.insert("KRW_DEBUG".into(), "true".into());

        let res = adapt_headers(&headers, &env);
        assert_eq!(res.context.env, "production");
        assert!(res.context.debug);
        assert_eq!(res.context.request_id, "req-rs-web-1");
        assert_eq!(res.token, "tok_axum");
    }

    #[test]
    fn test_unauthorized_json() {
        assert_eq!(
            unauthorized_json("denied", "req-rs-web-1"),
            r#"{"error":{"code":"UNAUTHORIZED","message":"denied","request_id":"req-rs-web-1"}}"#
        );
    }
}
