use krewire_errors::{ErrorCode, KrewireError};

pub const JSONRPC_VERSION: &str = "2.0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub id: u64,
    pub method: String,
    pub params_json: Option<String>,
}

impl Request {
    pub fn new(id: u64, method: impl Into<String>) -> Self {
        Self {
            id,
            method: method.into(),
            params_json: None,
        }
    }

    pub fn with_params_json(mut self, params_json: impl Into<String>) -> Self {
        self.params_json = Some(params_json.into());
        self
    }

    pub fn to_json(&self) -> Result<String, KrewireError> {
        if self.method.trim().is_empty() {
            return Err(KrewireError::new(
                ErrorCode::InvalidArgument,
                "MCP method must not be empty",
            ));
        }
        let method = escape_json(&self.method);
        match &self.params_json {
            Some(params) => Ok(format!(
                "{{\"jsonrpc\":\"{JSONRPC_VERSION}\",\"id\":{},\"method\":\"{method}\",\"params\":{params}}}",
                self.id
            )),
            None => Ok(format!(
                "{{\"jsonrpc\":\"{JSONRPC_VERSION}\",\"id\":{},\"method\":\"{method}\"}}",
                self.id
            )),
        }
    }
}

pub fn list_tools_request(id: u64) -> Request {
    Request::new(id, "tools/list")
}

pub fn call_tool_request(id: u64, name: &str, arguments_json: &str) -> Request {
    let escaped = escape_json(name);
    Request::new(id, "tools/call").with_params_json(format!(
        "{{\"name\":\"{escaped}\",\"arguments\":{arguments_json}}}"
    ))
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\x20' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_jsonrpc_requests() {
        let list = list_tools_request(1).to_json().unwrap();
        assert_eq!(list, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);

        let call = call_tool_request(2, "ping", r#"{"echo":"hi"}"#)
            .to_json()
            .unwrap();
        assert_eq!(
            call,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"ping","arguments":{"echo":"hi"}}}"#
        );
    }

    #[test]
    fn rejects_empty_method() {
        assert!(Request::new(1, "  ").to_json().is_err());
    }
}
