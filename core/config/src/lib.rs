use std::collections::{BTreeMap, HashMap};

use krewire_env::resolve_secret_refs;
use krewire_errors::KrewireError;

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<ConfigValue>),
    Object(BTreeMap<String, ConfigValue>),
}

/// Recursively expands `${env:NAME}` references inside string values.
pub fn expand_config_secrets(
    value: &ConfigValue,
    source: &HashMap<&str, &str>,
) -> Result<ConfigValue, KrewireError> {
    match value {
        ConfigValue::Null => Ok(ConfigValue::Null),
        ConfigValue::Bool(b) => Ok(ConfigValue::Bool(*b)),
        ConfigValue::Number(n) => Ok(ConfigValue::Number(*n)),
        ConfigValue::String(s) => Ok(ConfigValue::String(resolve_secret_refs(s, source)?)),
        ConfigValue::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(expand_config_secrets(item, source)?);
            }
            Ok(ConfigValue::Array(out))
        }
        ConfigValue::Object(map) => {
            let mut out = BTreeMap::new();
            for (k, v) in map {
                out.insert(k.clone(), expand_config_secrets(v, source)?);
            }
            Ok(ConfigValue::Object(out))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_nested_config_secrets() {
        let mut inner = BTreeMap::new();
        inner.insert(
            "token".to_string(),
            ConfigValue::String("Bearer ${env:API_KEY}".to_string()),
        );
        inner.insert("retries".to_string(), ConfigValue::Number(3.0));
        let cfg = ConfigValue::Object(BTreeMap::from([
            ("auth".to_string(), ConfigValue::Object(inner)),
            (
                "hosts".to_string(),
                ConfigValue::Array(vec![ConfigValue::String("${env:HOST}".to_string())]),
            ),
        ]));
        let env = HashMap::from([("API_KEY", "k1"), ("HOST", "api.example.com")]);
        let expanded = expand_config_secrets(&cfg, &env).unwrap();
        let ConfigValue::Object(root) = expanded else {
            panic!("expected object");
        };
        let ConfigValue::Object(auth) = &root["auth"] else {
            panic!("expected auth object");
        };
        assert_eq!(auth["token"], ConfigValue::String("Bearer k1".to_string()));
        assert_eq!(
            root["hosts"],
            ConfigValue::Array(vec![ConfigValue::String("api.example.com".to_string())])
        );
    }

    #[test]
    fn fails_on_missing_secret() {
        let cfg = ConfigValue::String("${env:MISSING}".to_string());
        assert!(expand_config_secrets(&cfg, &HashMap::new()).is_err());
    }
}
