use std::collections::HashMap;

use krewire_errors::{ErrorCode, KrewireError};

pub fn resolve_secret_refs(
    input: &str,
    source: &HashMap<&str, &str>,
) -> Result<String, KrewireError> {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("${env:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 6..];
        let Some(end) = after.find('}') else {
            return Err(KrewireError::new(
                ErrorCode::InvalidArgument,
                "unterminated ${env:...} reference",
            ));
        };
        let key = &after[..end];
        let val = source
            .get(key)
            .copied()
            .filter(|v| !v.is_empty())
            .ok_or_else(|| {
                KrewireError::new(
                    ErrorCode::InvalidArgument,
                    format!("unresolved secret reference: {key}"),
                )
            })?;
        out.push_str(val);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_secret_refs() {
        let map = HashMap::from([("API_KEY", "secret-123")]);
        let out = resolve_secret_refs("Bearer ${env:API_KEY}", &map).unwrap();
        assert_eq!(out, "Bearer secret-123");
        assert!(resolve_secret_refs("${env:MISSING}", &map).is_err());
    }
}
