use std::collections::HashMap;

pub struct MemoryCache<V> {
    entries: HashMap<String, (V, Option<u64>)>,
}

impl<V> Default for MemoryCache<V> {
    fn default() -> Self { Self { entries: HashMap::new() } }
}

impl<V: Clone> MemoryCache<V> {
    pub fn new() -> Self { Self::default() }
    pub fn set(&mut self, key: impl Into<String>, value: V, expires_at_ms: Option<u64>) {
        self.entries.insert(key.into(), (value, expires_at_ms));
    }
    pub fn get(&mut self, key: &str, now_ms: u64) -> Option<V> {
        if let Some((val, exp)) = self.entries.get(key) {
            if exp.is_some_and(|e| now_ms >= e) {
                self.entries.remove(key);
                return None;
            }
            return Some(val.clone());
        }
        None
    }
    pub fn remove(&mut self, key: &str) -> bool { self.entries.remove(key).is_some() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_ttl() {
        let mut c = MemoryCache::new();
        c.set("k", "v", Some(100));
        assert_eq!(c.get("k", 50), Some("v"));
        assert_eq!(c.get("k", 100), None);
    }
}
