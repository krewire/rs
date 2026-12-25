use std::collections::HashMap;

pub fn load_string(key: &str, default: &str, env: &HashMap<String, String>, prefix: &str) -> String {
    let full = format!("{prefix}{}", key.to_ascii_uppercase());
    env.get(&full).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| default.to_string())
}

pub fn load_bool(key: &str, default: bool, env: &HashMap<String, String>, prefix: &str) -> bool {
    let full = format!("{prefix}{}", key.to_ascii_uppercase());
    match env.get(&full).map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("1") | Some("true") | Some("yes") => true,
        Some("0") | Some("false") | Some("no") => false,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_precedence() {
        let mut env = HashMap::new();
        env.insert("KRW_ENV".into(), "prod".into());
        env.insert("KRW_DEBUG".into(), "true".into());
        assert_eq!(load_string("env", "local", &env, "KRW_"), "prod");
        assert!(load_bool("debug", false, &env, "KRW_"));
    }
}
